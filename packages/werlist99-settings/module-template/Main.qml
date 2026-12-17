import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("My Settings Module")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("My Settings Module")
            color: settingsTheme.text
            font.pixelSize: 19
            font.bold: true
        }

        Label {
            text: qsTr("Edit this page to build your own Settings module. This starter uses only the safe, allow-listed Werlist99 system information action.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Button {
            id: infoButton
            text: qsTr("Read system information")
            onClicked: systemActions.run(["info"])
            background: Rectangle {
                radius: 9
                color: infoButton.down ? settingsTheme.surfaceAlt : settingsTheme.surface
                border.color: settingsTheme.border
            }
            contentItem: Text {
                text: infoButton.text
                color: settingsTheme.text
                font: infoButton.font
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
        }

        TextArea {
            Layout.fillWidth: true
            Layout.fillHeight: true
            readOnly: true
            selectByMouse: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Working…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                radius: 10
                color: settingsTheme.surface
                border.color: settingsTheme.border
            }
        }
    }
}
