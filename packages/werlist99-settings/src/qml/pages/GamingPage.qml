import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Gaming Mode")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Check Gaming Mode status")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        SettingsButton {
            text: qsTr("Refresh status")
            onClicked: systemActions.run(["mode", "gaming", "status"])
        }

        TextArea {
            Layout.fillWidth: true
            Layout.preferredHeight: 100
            readOnly: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Checking…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 8
                border.color: settingsTheme.border
            }
        }

        Label {
            text: qsTr("Changing Gaming Mode can stop background processes and requires administrator access. This page is read-only; use the documented CLI only after saving your work.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
