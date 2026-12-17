#pragma once

#include <QObject>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <QVariantMap>
#include <QUrl>
#include <QSet>

class SystemActions final : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
    Q_PROPERTY(QString output READ output NOTIFY outputChanged)
    Q_PROPERTY(QVariantList settingsTools READ settingsTools CONSTANT)
    Q_PROPERTY(QVariantList settingsModules READ settingsModules NOTIFY settingsModulesChanged)
    Q_PROPERTY(QString settingsModulesDirectory READ settingsModulesDirectory CONSTANT)

public:
    explicit SystemActions(QObject *parent = nullptr);

    bool busy() const;
    QString output() const;
    QVariantList settingsTools() const;
    QVariantList settingsModules() const;
    QString settingsModulesDirectory() const;

    // Runs a narrow, explicitly allow-listed set of Werlist99 CLI operations.
    // Arguments are passed directly to QProcess; no shell is involved.
    Q_INVOKABLE void run(const QVariantList &arguments);

    // Opens only named desktop tools from fixed allow-lists.
    Q_INVOKABLE void openApplication(const QString &applicationId);
    Q_INVOKABLE void openSettingsTool(const QString &name);
    Q_INVOKABLE bool canOpenSettingsTool(const QString &name) const;
    Q_INVOKABLE void openSettingsModulesDirectory();
    Q_INVOKABLE void refreshSettingsModules();

signals:
    void busyChanged();
    void outputChanged();
    void commandFinished(const QString &output, int exitCode);
    void settingsModulesChanged();

private:
    bool isAllowed(const QStringList &arguments) const;
    static QString cliExecutable();
    void loadSettingsTools();
    bool isKnownSettingsTool(const QString &name) const;
    static QString settingsToolLauncher(const QString &name);
    void setBusy(bool busy);
    void setOutput(const QString &output);
    void appendOutput(const QString &chunk);
    void readProcessOutput();
    void finishProcess(int exitCode, QProcess::ExitStatus status);

    QProcess process_;
    QString output_;
    QVariantList settingsTools_;
    QVariantList settingsModules_;
    QSet<QString> settingsToolNames_;
    bool busy_ = false;
};
