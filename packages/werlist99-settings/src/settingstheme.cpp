#include "settingstheme.h"

#include <QGuiApplication>
#include <QPalette>
#include <QStandardPaths>
#include <QFile>
#include <QDir>
#include <QStringList>

SettingsTheme::SettingsTheme(QObject *parent)
    : QObject(parent), systemDark_(systemPrefersDark())
{
    connect(qGuiApp, &QGuiApplication::paletteChanged, this,
            [this](const QPalette &palette) {
                const bool nextSystemDark = palette.color(QPalette::Window).lightness() < 128;
                if (systemDark_ == nextSystemDark)
                    return;
                systemDark_ = nextSystemDark;
                if (mode_ == QStringLiteral("auto"))
                    setMode(mode_);
            });

    mode_ = readMode();
    if (mode_ != QStringLiteral("light") && mode_ != QStringLiteral("dark")
        && mode_ != QStringLiteral("auto")) {
        mode_ = QStringLiteral("auto");
    }

    dark_ = mode_ == QStringLiteral("dark")
        || (mode_ == QStringLiteral("auto") && systemDark_);
}

QString SettingsTheme::mode() const { return mode_; }
bool SettingsTheme::dark() const { return dark_; }
bool SettingsTheme::rightToLeft() const
{
    return QGuiApplication::layoutDirection() == Qt::RightToLeft;
}

QColor SettingsTheme::background() const
{
    return dark_ ? QColor(QStringLiteral("#1C1C1E")) : QColor(QStringLiteral("#F5F5F7"));
}

QColor SettingsTheme::sidebar() const
{
    return dark_ ? QColor(QStringLiteral("#242426")) : QColor(QStringLiteral("#ECECF0"));
}

QColor SettingsTheme::surface() const
{
    return dark_ ? QColor(QStringLiteral("#2C2C2E")) : QColor(QStringLiteral("#FFFFFF"));
}

QColor SettingsTheme::surfaceAlt() const
{
    return dark_ ? QColor(QStringLiteral("#3A3A3C")) : QColor(QStringLiteral("#F0F0F2"));
}

QColor SettingsTheme::text() const
{
    return dark_ ? QColor(QStringLiteral("#F5F5F7")) : QColor(QStringLiteral("#1D1D1F"));
}

QColor SettingsTheme::mutedText() const
{
    return dark_ ? QColor(QStringLiteral("#A1A1A6")) : QColor(QStringLiteral("#6E6E73"));
}

QColor SettingsTheme::border() const
{
    return dark_ ? QColor(QStringLiteral("#48484A")) : QColor(QStringLiteral("#D2D2D7"));
}

QColor SettingsTheme::accent() const
{
    return dark_ ? QColor(QStringLiteral("#0A84FF")) : QColor(QStringLiteral("#007AFF"));
}

QColor SettingsTheme::selection() const
{
    return dark_ ? QColor(QStringLiteral("#263F59")) : QColor(QStringLiteral("#DCEBFF"));
}

QColor SettingsTheme::danger() const
{
    return dark_ ? QColor(QStringLiteral("#FF6961")) : QColor(QStringLiteral("#C62828"));
}

void SettingsTheme::setMode(const QString &mode)
{
    const QString normalized = mode.trimmed().toLower();
    if (normalized != QStringLiteral("light") && normalized != QStringLiteral("dark")
        && normalized != QStringLiteral("auto")) {
        return;
    }

    const bool nextDark = normalized == QStringLiteral("dark")
        || (normalized == QStringLiteral("auto") && systemDark_);
    const bool modeChangedValue = mode_ != normalized;
    const bool paletteChangedValue = dark_ != nextDark;
    if (!modeChangedValue && !paletteChangedValue)
        return;

    mode_ = normalized;
    dark_ = nextDark;
    if (modeChangedValue)
        emit modeChanged();
    if (paletteChangedValue)
        emit paletteChanged();
}

QString SettingsTheme::readMode()
{
    const QString key = QStringLiteral("theme.dark");
    QString value = QStringLiteral("auto");
    const QString userPath = QDir(QStandardPaths::writableLocation(QStandardPaths::ConfigLocation))
                                 .filePath(QStringLiteral("werlist99/settings.conf"));
    const QStringList paths = {
        QStringLiteral("/usr/share/werlist99/settings.defaults"),
        QStringLiteral("/etc/werlist99/settings.conf"),
        userPath,
    };

    for (const QString &path : paths) {
        QFile file(path);
        if (!file.open(QIODevice::ReadOnly | QIODevice::Text))
            continue;
        while (!file.atEnd()) {
            const QString line = QString::fromUtf8(file.readLine()).trimmed();
            if (line.startsWith(QLatin1Char('#')))
                continue;
            const qsizetype separator = line.indexOf(QLatin1Char('='));
            if (separator < 0 || line.left(separator).trimmed() != key)
                continue;
            value = line.mid(separator + 1).trimmed();
        }
    }

    const QString normalized = value.toLower();
    if (normalized == QStringLiteral("true") || normalized == QStringLiteral("1")
        || normalized == QStringLiteral("yes") || normalized == QStringLiteral("dark")) {
        return QStringLiteral("dark");
    }
    if (normalized == QStringLiteral("false") || normalized == QStringLiteral("0")
        || normalized == QStringLiteral("no") || normalized == QStringLiteral("light")) {
        return QStringLiteral("light");
    }
    return QStringLiteral("auto");
}

bool SettingsTheme::systemPrefersDark()
{
    const QColor window = QGuiApplication::palette().color(QPalette::Window);
    return window.lightness() < 128;
}
