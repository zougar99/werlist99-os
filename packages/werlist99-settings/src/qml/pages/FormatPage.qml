import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Format Mode")

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        Label {
            text: qsTr("Destructive operation")
            color: settingsTheme.danger
            font.pixelSize: 19
            font.bold: true
        }

        Label {
            text: qsTr("Format Mode can remove personal files and reset the system. This Settings page will not collect a format password or start a wipe.")
            color: settingsTheme.text
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Label {
            text: qsTr("Before using the command-line workflow, make and verify an external backup and read the Format Mode guide.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Label {
            text: qsTr("Command: werlist99 format")
            color: settingsTheme.accent
            font.family: "monospace"
        }

        Item { Layout.fillHeight: true }
    }
}
