import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Privacy & Security")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Privacy dashboard and notification controls")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        RowLayout {
            Layout.fillWidth: true
            SettingsButton {
                text: qsTr("Refresh privacy report")
                onClicked: systemActions.run(["privacy", "dashboard"])
            }
            SettingsButton {
                text: qsTr("Enable Do Not Disturb")
                onClicked: systemActions.run(["dnd", "on"])
            }
            SettingsButton {
                text: qsTr("Disable Do Not Disturb")
                onClicked: systemActions.run(["dnd", "off"])
            }
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Collecting report…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 8
                border.color: settingsTheme.border
            }
        }

        Label {
            text: qsTr("Firewall and permission changes remain in their dedicated system tools; this page does not request root access.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }
}
