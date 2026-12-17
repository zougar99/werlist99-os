import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Sound")

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        Label {
            text: qsTr("Choose audio devices and adjust output, microphone and application volumes.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        SettingsButton {
            text: qsTr("Open Sound Settings")
            onClicked: systemActions.openApplication("audio")
        }

        Label {
            text: qsTr("Werlist99 uses PipeWire. The mixer opens in a separate window.")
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
