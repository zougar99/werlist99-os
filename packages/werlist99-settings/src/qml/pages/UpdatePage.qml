import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Update & Recovery")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Updates and recovery")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        RowLayout {
            Layout.fillWidth: true
            SettingsButton {
                text: qsTr("Check Werlist99 updates")
                onClicked: systemActions.run(["update-check", "--once"])
            }
            SettingsButton {
                text: qsTr("Check system health")
                onClicked: systemActions.run(["doctor"])
            }
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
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
            text: qsTr("Applying updates and rolling back snapshots are not started from this page. Review the results, then use `werlist99 update` or the recovery guide from a terminal.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }
}
