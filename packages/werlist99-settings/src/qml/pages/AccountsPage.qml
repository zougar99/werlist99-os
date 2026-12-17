import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Accounts")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("User accounts")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            text: qsTr("Account creation, password changes and login policy are managed by the system account tools. This page does not change passwords or enable automatic login.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Label {
            text: qsTr("For security, do not share passwords in support requests or paste them into a terminal command.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
