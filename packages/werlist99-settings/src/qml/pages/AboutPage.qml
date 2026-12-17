import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("About")

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        Label {
            text: qsTr("Werlist99 OS")
            color: settingsTheme.text
            font.pixelSize: 22
            font.bold: true
        }

        Label {
            text: qsTr("Personal desktop system based on Arch Linux.")
            color: settingsTheme.accent
        }

        SettingsButton {
            text: qsTr("System information")
            onClicked: systemActions.run(["info"])
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Loading system information…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 8
                border.color: settingsTheme.border
            }
        }
    }
}
