#include "systemactions.h"
#include "settingstheme.h"

#include <QGuiApplication>
#include <QLocale>
#include <QQmlApplicationEngine>
#include <QQmlComponent>
#include <QQmlContext>
#include <QQmlError>
#include <QDebug>
#include <QStringList>
#include <QUrl>
#include <QVariantMap>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("werlist99-settings"));
    app.setOrganizationName(QStringLiteral("Werlist99"));
    if (QLocale().textDirection() == Qt::RightToLeft)
        app.setLayoutDirection(Qt::RightToLeft);

    SettingsTheme settingsTheme;
    SystemActions systemActions;
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty(QStringLiteral("systemActions"), &systemActions);
    engine.rootContext()->setContextProperty(QStringLiteral("settingsTheme"), &settingsTheme);
    engine.load(QUrl(QStringLiteral("qrc:/qml/main.qml")));

    if (engine.rootObjects().isEmpty())
        return 1;

    // CI uses this switch with QT_QPA_PLATFORM=offscreen to validate the
    // entry point, every bundled page, and any discovered external modules.
    if (app.arguments().contains(QStringLiteral("--smoke-test"))) {
        const auto reportErrors = [](const QQmlComponent &component) {
            for (const QQmlError &error : component.errors())
                qCritical().noquote() << error.toString();
        };
        const QStringList pages = {
            QStringLiteral("NetworkPage.qml"),
            QStringLiteral("SoundPage.qml"),
            QStringLiteral("PersonalizationPage.qml"),
            QStringLiteral("SystemPage.qml"),
            QStringLiteral("PrivacyPage.qml"),
            QStringLiteral("GamingPage.qml"),
            QStringLiteral("FeaturesPage.qml"),
            QStringLiteral("FormatPage.qml"),
            QStringLiteral("AppsPage.qml"),
            QStringLiteral("AccountsPage.qml"),
            QStringLiteral("LanguagePage.qml"),
            QStringLiteral("AccessibilityPage.qml"),
            QStringLiteral("UpdatePage.qml"),
            QStringLiteral("SettingsToolsPage.qml"),
            QStringLiteral("AboutPage.qml"),
        };

        for (const QString &page : pages) {
            QQmlComponent component(&engine, QUrl(QStringLiteral("qrc:/qml/") + page));
            if (component.isError()) {
                qCritical().noquote() << "Could not compile Settings page:" << page;
                reportErrors(component);
                return 2;
            }
            QObject *instance = component.create();
            if (!instance) {
                qCritical().noquote() << "Could not instantiate Settings page:" << page;
                reportErrors(component);
                return 2;
            }
            delete instance;
        }

        for (const QVariant &entry : systemActions.settingsModules()) {
            const QVariantMap module = entry.toMap();
            QQmlComponent component(&engine, QUrl(module.value(QStringLiteral("entrypoint")).toString()));
            if (component.isError()) {
                qCritical().noquote() << "Could not compile Settings module:"
                                      << module.value(QStringLiteral("id")).toString();
                reportErrors(component);
                return 3;
            }
            QObject *instance = component.create();
            if (!instance) {
                qCritical().noquote() << "Could not instantiate Settings module:"
                                      << module.value(QStringLiteral("id")).toString();
                reportErrors(component);
                return 3;
            }
            delete instance;
        }
        return 0;
    }

    return app.exec();
}
