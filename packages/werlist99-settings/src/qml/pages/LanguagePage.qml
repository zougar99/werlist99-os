import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Time & Language")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Keyboard input")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            text: qsTr("Configure input methods and keyboard sources. The keyboard layout switcher is available from the desktop session.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        SettingsButton {
            text: qsTr("Open input method settings")
            onClicked: systemActions.openApplication("keyboard")
        }

        Label {
            text: qsTr("Changing system language, region and clock settings requires administrator approval and is not performed by this page yet.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
