import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("System")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Device and system health")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Flow {
            Layout.fillWidth: true
            spacing: 8

            SettingsButton {
                text: qsTr("System information")
                onClicked: systemActions.run(["info"])
            }
            SettingsButton {
                text: qsTr("Run health check")
                onClicked: systemActions.run(["doctor"])
            }
            SettingsButton {
                text: qsTr("Connected displays")
                onClicked: systemActions.run(["display", "list"])
            }
            SettingsButton {
                text: qsTr("Arrange displays")
                onClicked: systemActions.openApplication("display")
            }
        }

        Label {
            text: qsTr("Connected outputs are read from the current Wayland or X11 session. Use the open-source wdisplays tool to arrange monitors; kanshi is available for persistent per-dock or per-monitor profiles.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            selectByMouse: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Checking…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 10
                border.color: settingsTheme.border
            }
        }
    }
}
