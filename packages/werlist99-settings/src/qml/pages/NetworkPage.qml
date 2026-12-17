import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Network & Internet")

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        Label {
            text: qsTr("Manage Wi-Fi, wired networks, VPNs and saved connections.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        SettingsButton {
            text: qsTr("Open Network Connections")
            onClicked: systemActions.openApplication("network")
        }

        Label {
            text: qsTr("The connection editor opens as a separate system tool.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Label {
            text: systemActions.output
            color: settingsTheme.accent
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
