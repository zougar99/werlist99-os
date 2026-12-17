import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Werlist99 Features")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Feature availability")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        SettingsButton {
            text: qsTr("Refresh feature list")
            onClicked: systemActions.run(["features", "list"])
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Loading…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                color: settingsTheme.surface
                radius: 8
                border.color: settingsTheme.border
            }
        }
    }
}
