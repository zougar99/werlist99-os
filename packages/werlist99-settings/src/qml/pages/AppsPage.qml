import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Apps")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Installed applications")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        SettingsButton {
            text: qsTr("Refresh installed apps")
            onClicked: systemActions.run(["store", "list"])
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Loading installed apps…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 8
                border.color: settingsTheme.border
            }
        }

        Label {
            text: qsTr("Install and remove software from a terminal with `werlist99 store` so privileged package changes stay explicit.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }
}
