#include "systemactions.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonParseError>
#include <QMap>
#include <QRegularExpression>
#include <QStandardPaths>
#include <QTextStream>
#include <QUrl>
#include <QVariant>

#include <initializer_list>

namespace {
constexpr qsizetype MaxOutputCharacters = 64 * 1024;

bool isOneOf(const QString &value, std::initializer_list<const char *> choices)
{
    for (const char *choice : choices) {
        if (value == QLatin1StringView(choice))
            return true;
    }
    return false;
}
} // namespace

SystemActions::SystemActions(QObject *parent)
    : QObject(parent)
{
    loadSettingsTools();
    refreshSettingsModules();

    connect(&process_, &QProcess::readyReadStandardOutput,
            this, &SystemActions::readProcessOutput);
    connect(&process_, &QProcess::readyReadStandardError,
            this, &SystemActions::readProcessOutput);
    connect(&process_, qOverload<int, QProcess::ExitStatus>(&QProcess::finished),
            this, &SystemActions::finishProcess);
    connect(&process_, &QProcess::errorOccurred, this,
            [this](QProcess::ProcessError error) {
                if (error != QProcess::FailedToStart || !busy_)
                    return;

                setBusy(false);
                setOutput(tr("Could not start the Werlist99 command-line tool."));
                emit commandFinished(output_, 127);
            });
}

bool SystemActions::busy() const
{
    return busy_;
}

QString SystemActions::output() const
{
    return output_;
}

QVariantList SystemActions::settingsTools() const
{
    return settingsTools_;
}

QVariantList SystemActions::settingsModules() const
{
    return settingsModules_;
}

QString SystemActions::settingsModulesDirectory() const
{
    const QString overridePath = qEnvironmentVariable("WERLIST99_SETTINGS_MODULES_DIR");
    if (!overridePath.isEmpty())
        return QDir::cleanPath(overridePath);

    return QDir(QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation))
        .filePath(QStringLiteral("werlist99/settings/modules"));
}

void SystemActions::loadSettingsTools()
{
    settingsTools_.clear();
    settingsToolNames_.clear();

    QString catalogPath = qEnvironmentVariable("WERLIST99_TOOLBOX_CONF");
    if (catalogPath.isEmpty())
        catalogPath = QStringLiteral("/etc/werlist99/toolbox.conf");

    QFile catalog(catalogPath);
    if (!catalog.open(QIODevice::ReadOnly | QIODevice::Text)) {
        catalog.setFileName(QStringLiteral(":/qml/toolbox.conf"));
        if (!catalog.open(QIODevice::ReadOnly | QIODevice::Text))
            return;
    }

    QTextStream stream(&catalog);
    const QRegularExpression safeToolName(QStringLiteral("^[A-Za-z0-9][A-Za-z0-9 _-]{0,79}$"));
    while (!stream.atEnd()) {
        const QString line = stream.readLine().trimmed();
        if (line.isEmpty() || line.startsWith(QLatin1Char('#')))
            continue;

        const QStringList fields = line.split(QLatin1Char('|'));
        if (fields.size() != 6 || fields.at(0) != QStringLiteral("settings"))
            continue;

        const QString name = fields.at(1).trimmed();
        const QString package = fields.at(2).trimmed();
        const QString license = fields.at(3).trimmed();
        const QString source = fields.at(4).trimmed();
        const QString description = fields.at(5).trimmed();
        const QUrl sourceUrl(source);
        if (!safeToolName.match(name).hasMatch() || package.isEmpty() || license.isEmpty()
            || !sourceUrl.isValid() || sourceUrl.scheme() != QStringLiteral("https")) {
            continue;
        }

        const QString launcher = settingsToolLauncher(name);
        QVariantMap tool;
        tool.insert(QStringLiteral("name"), name);
        tool.insert(QStringLiteral("category"), fields.at(0));
        tool.insert(QStringLiteral("package"), package);
        tool.insert(QStringLiteral("license"), license);
        tool.insert(QStringLiteral("source"), source);
        tool.insert(QStringLiteral("description"), description);
        tool.insert(QStringLiteral("launcher"), launcher);
        tool.insert(QStringLiteral("installed"), !launcher.isEmpty()
                    && !QStandardPaths::findExecutable(launcher).isEmpty());
        settingsTools_.append(tool);
        settingsToolNames_.insert(name);
    }
}

void SystemActions::refreshSettingsModules()
{
    QMap<QString, QVariantMap> discovered;
    const QStringList roots = {
        QStringLiteral("/usr/share/werlist99/settings/modules"),
        QStringLiteral("/usr/local/share/werlist99/settings/modules"),
        settingsModulesDirectory(),
    };
    const QRegularExpression validId(QStringLiteral("^[a-z0-9][a-z0-9_-]{0,63}$"));

    for (const QString &rootPath : roots) {
        QDir root(rootPath);
        if (!root.exists())
            continue;

        const QFileInfoList moduleDirectories = root.entryInfoList(
            QDir::Dirs | QDir::NoDotAndDotDot | QDir::NoSymLinks, QDir::Name);
        for (const QFileInfo &moduleInfo : moduleDirectories) {
            const QString moduleDirectory = moduleInfo.canonicalFilePath();
            if (moduleDirectory.isEmpty())
                continue;

            QFile manifest(QDir(moduleDirectory).filePath(QStringLiteral("manifest.json")));
            if (!manifest.open(QIODevice::ReadOnly))
                continue;

            QJsonParseError parseError;
            const QJsonDocument document = QJsonDocument::fromJson(manifest.readAll(), &parseError);
            if (parseError.error != QJsonParseError::NoError || !document.isObject())
                continue;

            const QJsonObject object = document.object();
            const QString id = object.value(QStringLiteral("id")).toString().trimmed();
            const QString name = object.value(QStringLiteral("name")).toString().trimmed();
            const QString license = object.value(QStringLiteral("license")).toString().trimmed();
            const QString category = object.value(QStringLiteral("category")).toString().trimmed();
            const QString description = object.value(QStringLiteral("description")).toString().trimmed();
            QString entrypoint = object.value(QStringLiteral("entrypoint")).toString().trimmed();
            const QString version = object.value(QStringLiteral("version")).toString().trimmed();
            QString source = object.value(QStringLiteral("source")).toString().trimmed();

            if (!validId.match(id).hasMatch() || name.isEmpty() || name.size() > 80
                || license.isEmpty() || license.size() > 64 || description.size() > 240) {
                continue;
            }
            if (entrypoint.isEmpty())
                entrypoint = QStringLiteral("Main.qml");
            if (QDir::isAbsolutePath(entrypoint) || entrypoint.contains(QLatin1Char('\\')))
                continue;

            const QFileInfo entryInfo(QDir(moduleDirectory).filePath(entrypoint));
            const QString canonicalEntrypoint = entryInfo.canonicalFilePath();
            const QString allowedPrefix = moduleDirectory + QDir::separator();
            if (!entryInfo.isFile() || entryInfo.suffix().compare(QStringLiteral("qml"), Qt::CaseInsensitive) != 0
                || canonicalEntrypoint.isEmpty() || !canonicalEntrypoint.startsWith(allowedPrefix)) {
                continue;
            }

            if (!source.isEmpty()) {
                const QUrl sourceUrl(source);
                if (!sourceUrl.isValid() || sourceUrl.scheme() != QStringLiteral("https"))
                    source.clear();
            }

            QVariantMap module;
            module.insert(QStringLiteral("id"), id);
            module.insert(QStringLiteral("name"), name);
            module.insert(QStringLiteral("category"), category.isEmpty()
                          ? QStringLiteral("Extensions") : category);
            module.insert(QStringLiteral("description"), description);
            module.insert(QStringLiteral("version"), version);
            module.insert(QStringLiteral("license"), license);
            module.insert(QStringLiteral("source"), source);
            module.insert(QStringLiteral("entrypoint"), QUrl::fromLocalFile(canonicalEntrypoint).toString());
            module.insert(QStringLiteral("directory"), moduleDirectory);
            discovered.insert(id, module); // user modules later in the list can override system modules
        }
    }

    QVariantList nextModules;
    for (auto it = discovered.cbegin(); it != discovered.cend(); ++it)
        nextModules.append(it.value());

    settingsModules_ = nextModules;
    emit settingsModulesChanged(); // also forces modified entrypoints to reload during development
}

bool SystemActions::isKnownSettingsTool(const QString &name) const
{
    return settingsToolNames_.contains(name);
}

QString SystemActions::settingsToolLauncher(const QString &name)
{
    static const QMap<QString, QString> launchers = {
        {QStringLiteral("GNOME Control Center"), QStringLiteral("gnome-control-center")},
        {QStringLiteral("KDE System Settings"), QStringLiteral("systemsettings")},
        {QStringLiteral("LXQt Config"), QStringLiteral("lxqt-config")},
        {QStringLiteral("nwg-look"), QStringLiteral("nwg-look")},
        {QStringLiteral("LXAppearance"), QStringLiteral("lxappearance")},
        {QStringLiteral("qt5ct"), QStringLiteral("qt5ct")},
        {QStringLiteral("qt6ct"), QStringLiteral("qt6ct")},
        {QStringLiteral("Kvantum"), QStringLiteral("kvantummanager")},
        {QStringLiteral("dconf Editor"), QStringLiteral("dconf-editor")},
        {QStringLiteral("Pavucontrol"), QStringLiteral("pavucontrol")},
        {QStringLiteral("Blueman"), QStringLiteral("blueman-manager")},
        {QStringLiteral("Network Connections"), QStringLiteral("nm-connection-editor")},
        {QStringLiteral("wdisplays"), QStringLiteral("wdisplays")},
        {QStringLiteral("Flatseal"), QStringLiteral("flatseal")},
        {QStringLiteral("GNOME Disks"), QStringLiteral("gnome-disks")},
        {QStringLiteral("Gufw"), QStringLiteral("gufw")},
    };
    return launchers.value(name);
}

void SystemActions::run(const QVariantList &values)
{
    if (busy_) {
        setOutput(tr("Another settings action is still running."));
        return;
    }

    QStringList arguments;
    arguments.reserve(values.size());
    for (const QVariant &value : values)
        arguments.append(value.toString());

    if (!isAllowed(arguments)) {
        setOutput(tr("This action is not available from Settings."));
        emit commandFinished(output_, 126);
        return;
    }

    const QString program = cliExecutable();
    if (program.isEmpty()) {
        setOutput(tr("Werlist99 CLI was not found. Check that werlist99-base is installed."));
        emit commandFinished(output_, 127);
        return;
    }

    setOutput(QString());
    setBusy(true);
    process_.setProgram(program);
    process_.setArguments(arguments);
    process_.start();
}

void SystemActions::openApplication(const QString &applicationId)
{
    static const QMap<QString, QString> applications = {
        {QStringLiteral("network"), QStringLiteral("nm-connection-editor")},
        {QStringLiteral("audio"), QStringLiteral("pavucontrol")},
        {QStringLiteral("display"), QStringLiteral("wdisplays")},
        {QStringLiteral("keyboard"), QStringLiteral("fcitx5-configtool")},
        {QStringLiteral("files"), QStringLiteral("thunar")},
        {QStringLiteral("gnome-control-center"), QStringLiteral("gnome-control-center")},
        {QStringLiteral("systemsettings"), QStringLiteral("systemsettings")},
        {QStringLiteral("lxqt-config"), QStringLiteral("lxqt-config")},
        {QStringLiteral("nwg-look"), QStringLiteral("nwg-look")},
        {QStringLiteral("lxappearance"), QStringLiteral("lxappearance")},
        {QStringLiteral("qt5ct"), QStringLiteral("qt5ct")},
        {QStringLiteral("qt6ct"), QStringLiteral("qt6ct")},
        {QStringLiteral("kvantummanager"), QStringLiteral("kvantummanager")},
        {QStringLiteral("dconf-editor"), QStringLiteral("dconf-editor")},
        {QStringLiteral("blueman-manager"), QStringLiteral("blueman-manager")},
        {QStringLiteral("flatseal"), QStringLiteral("flatseal")},
        {QStringLiteral("gnome-disks"), QStringLiteral("gnome-disks")},
        {QStringLiteral("gufw"), QStringLiteral("gufw")},
    };

    const auto entry = applications.constFind(applicationId);
    if (entry == applications.cend()) {
        setOutput(tr("This application is not available from Settings."));
        return;
    }

    const QString executable = QStandardPaths::findExecutable(*entry);
    if (executable.isEmpty()) {
        setOutput(tr("Required application is not installed: %1").arg(*entry));
        return;
    }

    if (!QProcess::startDetached(executable, QStringList{})) {
        setOutput(tr("Could not open %1.").arg(*entry));
        return;
    }

    setOutput(tr("Opened %1.").arg(*entry));
}

bool SystemActions::canOpenSettingsTool(const QString &name) const
{
    const QString launcher = settingsToolLauncher(name);
    return !launcher.isEmpty() && !QStandardPaths::findExecutable(launcher).isEmpty();
}

void SystemActions::openSettingsTool(const QString &name)
{
    if (!isKnownSettingsTool(name)) {
        setOutput(tr("This tool is not in the open-source Settings catalog."));
        return;
    }

    const QString launcher = settingsToolLauncher(name);
    if (launcher.isEmpty()) {
        setOutput(tr("%1 is a command-line or service tool. Use `werlist99 toolbox info` for its source and details.")
                       .arg(name));
        return;
    }

    const QString executable = QStandardPaths::findExecutable(launcher);
    if (executable.isEmpty()) {
        setOutput(tr("%1 is optional and is not installed. Install it with `werlist99 toolbox install`.")
                       .arg(name));
        return;
    }

    if (!QProcess::startDetached(executable, QStringList{})) {
        setOutput(tr("Could not open %1.").arg(name));
        return;
    }
    setOutput(tr("Opened %1.").arg(name));
}

void SystemActions::openSettingsModulesDirectory()
{
    const QString path = settingsModulesDirectory();
    if (!QDir().mkpath(path)) {
        setOutput(tr("Could not create the user Settings modules folder: %1").arg(path));
        return;
    }

    const QString fileManager = QStandardPaths::findExecutable(QStringLiteral("thunar"));
    if (fileManager.isEmpty()) {
        setOutput(tr("File manager not found. Settings modules live at: %1").arg(path));
        return;
    }
    if (!QProcess::startDetached(fileManager, {path})) {
        setOutput(tr("Could not open the Settings modules folder: %1").arg(path));
        return;
    }
    setOutput(tr("Opened the user Settings modules folder: %1").arg(path));
}

bool SystemActions::isAllowed(const QStringList &arguments) const
{
    if (arguments.isEmpty())
        return false;

    const QString &command = arguments.at(0);

    if (command == QLatin1StringView("layout")) {
        if (arguments.size() == 2)
            return isOneOf(arguments.at(1), {"current", "list"});
        if (arguments.size() == 3 && arguments.at(1) == QLatin1StringView("set"))
            return isOneOf(arguments.at(2), {"hybrid", "windows11", "macos", "minimal", "gaming"});
        return false;
    }

    if (command == QLatin1StringView("mode")) {
        return arguments.size() == 3
            && arguments.at(1) == QLatin1StringView("gaming")
            && arguments.at(2) == QLatin1StringView("status");
    }

    if (command == QLatin1StringView("dnd")) {
        return arguments.size() == 2
            && isOneOf(arguments.at(1), {"status", "on", "off", "toggle"});
    }

    if (command == QLatin1StringView("privacy")) {
        return arguments.size() == 2
            && isOneOf(arguments.at(1), {"dashboard", "mic", "cam", "network", "dns", "blocks"});
    }

    if (command == QLatin1StringView("features"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("list");

    if (command == QLatin1StringView("display"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("list");

    if (command == QLatin1StringView("power"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("status");

    if (command == QLatin1StringView("vault"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("status");

    if (command == QLatin1StringView("store"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("list");

    if (command == QLatin1StringView("update-check"))
        return arguments.size() == 2 && arguments.at(1) == QLatin1StringView("--once");

    if (command == QLatin1StringView("info")
        || command == QLatin1StringView("about")
        || command == QLatin1StringView("doctor")
        || command == QLatin1StringView("status")
        || command == QLatin1StringView("version")) {
        return arguments.size() == 1;
    }

    if (command == QLatin1StringView("settings")) {
        static const QStringList supportedKeys = {
            QStringLiteral("theme.dark"),
            QStringLiteral("keyboard.personality"),
            QStringLiteral("windows.buttons"),
        };

        if (arguments.size() == 4
            && arguments.at(1) == QLatin1StringView("--user")
            && arguments.at(2) == QLatin1StringView("get")) {
            return supportedKeys.contains(arguments.at(3));
        }

        if (arguments.size() != 5
            || arguments.at(1) != QLatin1StringView("--user")
            || arguments.at(2) != QLatin1StringView("set")) {
            return false;
        }

        const QString &key = arguments.at(3);
        const QString &value = arguments.at(4);
        if (!supportedKeys.contains(key))
            return false;

        if (key == QLatin1StringView("theme.dark"))
            return isOneOf(value, {"auto", "true", "false"});
        if (key == QLatin1StringView("keyboard.personality"))
            return isOneOf(value, {"Windows shortcuts", "macOS shortcuts", "Linux shortcuts"});
        if (key == QLatin1StringView("windows.buttons"))
            return isOneOf(value, {"Right (Windows style)", "Left (macOS style)"});
    }

    if (command == QLatin1StringView("toolbox")) {
        return arguments.size() == 3
            && isOneOf(arguments.at(1), {"info", "source", "develop"})
            && isKnownSettingsTool(arguments.at(2));
    }

    return false;
}

QString SystemActions::cliExecutable()
{
    const QString overridePath = qEnvironmentVariable("WERLIST99_CLI");
    if (!overridePath.isEmpty() && QFileInfo(overridePath).isExecutable())
        return overridePath;

    const QString fromPath = QStandardPaths::findExecutable(QStringLiteral("werlist99"));
    if (!fromPath.isEmpty())
        return fromPath;

    const QString installedPath = QStringLiteral("/usr/local/bin/werlist99");
    if (QFileInfo(installedPath).isExecutable())
        return installedPath;

    return QString();
}

void SystemActions::setBusy(bool busy)
{
    if (busy_ == busy)
        return;
    busy_ = busy;
    emit busyChanged();
}

void SystemActions::setOutput(const QString &output)
{
    if (output_ == output)
        return;
    output_ = output;
    emit outputChanged();
}

void SystemActions::appendOutput(const QString &chunk)
{
    if (chunk.isEmpty())
        return;

    QString updated = output_ + chunk;
    if (updated.size() > MaxOutputCharacters)
        updated = updated.right(MaxOutputCharacters);
    setOutput(updated);
}

void SystemActions::readProcessOutput()
{
    appendOutput(QString::fromLocal8Bit(process_.readAllStandardOutput()));
    appendOutput(QString::fromLocal8Bit(process_.readAllStandardError()));
}

void SystemActions::finishProcess(int exitCode, QProcess::ExitStatus status)
{
    readProcessOutput();
    setBusy(false);

    QString result = output_.trimmed();
    if (result.isEmpty()) {
        result = status == QProcess::NormalExit && exitCode == 0
            ? tr("Completed.")
            : tr("The command failed with exit code %1.").arg(exitCode);
    }
    setOutput(result);
    emit commandFinished(output_, status == QProcess::NormalExit ? exitCode : 128 + exitCode);
}
