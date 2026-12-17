import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Personalization")

    ColumnLayout {
        anchors.fill: parent
        spacing: 18

        Label {
            text: qsTr("Appearance")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            text: qsTr("Choose the appearance for Werlist99 Settings. Auto follows the system palette; your choice is saved for the next launch.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        RowLayout {
            spacing: 8

            SettingsButton {
                text: qsTr("Light")
                enabled: !systemActions.busy
                selected: settingsTheme.mode === "light"
                onClicked: setAppearance("light")
            }
            SettingsButton {
                text: qsTr("Dark")
                enabled: !systemActions.busy
                selected: settingsTheme.mode === "dark"
                onClicked: setAppearance("dark")
            }
            SettingsButton {
                text: qsTr("Auto")
                enabled: !systemActions.busy
                selected: settingsTheme.mode === "auto"
                onClicked: setAppearance("auto")
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 1
            color: settingsTheme.border
        }

        Label {
            text: qsTr("Desktop layout")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            text: qsTr("Choose a preset. Werlist99 applies it to your current desktop session.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Flow {
            Layout.fillWidth: true
            spacing: 9

            Repeater {
                model: [
                    { name: "hybrid", label: qsTr("Hybrid") },
                    { name: "windows11", label: qsTr("Windows 11") },
                    { name: "macos", label: qsTr("macOS") },
                    { name: "minimal", label: qsTr("Minimal") },
                    { name: "gaming", label: qsTr("Gaming") }
                ]

                delegate: SettingsButton {
                    required property string name
                    required property string label
                    text: label
                    onClicked: systemActions.run(["layout", "set", name])
                }
            }
        }

        SettingsButton {
            text: qsTr("Show current layout")
            onClicked: systemActions.run(["layout", "current"])
        }

        TextArea {
            Layout.fillWidth: true
            Layout.preferredHeight: 90
            readOnly: true
            wrapMode: TextEdit.Wrap
            selectByMouse: true
            text: systemActions.busy ? qsTr("Applying…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 10
                border.color: settingsTheme.border
            }
        }

        Label {
            text: qsTr("The appearance selector changes this Settings app and saves theme.dark. GTK and Qt application themes remain configurable through their open-source tools.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }

    function setAppearance(mode) {
        settingsTheme.mode = mode
        const storedValue = mode === "dark" ? "true" : mode === "light" ? "false" : "auto"
        systemActions.run(["settings", "--user", "set", "theme.dark", storedValue])
    }
}
