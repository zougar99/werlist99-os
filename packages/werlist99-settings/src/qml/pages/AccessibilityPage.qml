import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Accessibility")

    ColumnLayout {
        anchors.fill: parent
        spacing: 12

        Label {
            text: qsTr("Accessibility options")
            color: settingsTheme.text
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            text: qsTr("High contrast, screen reader, keyboard assistance and per-application scaling are not yet connected to the desktop session. No inactive switches are shown here as if they worked.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Label {
            text: qsTr("Use the accessibility controls provided by the application you are configuring until this page is completed.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        Item { Layout.fillHeight: true }
    }
}
