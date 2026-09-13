import QtQuick
import QtQuick.Controls
import QtCore

Page {
    title: qsTr("About")

    Process { id: sysProc; command: ["werlist99", "status"] }

    Column {
        anchors.centerIn: parent
        spacing: 12
        width: 440

        Rectangle {
            width: 72; height: 72; radius: 18
            color: "#0078D4"
            anchors.horizontalCenter: parent.horizontalCenter
            Label { anchors.centerIn: parent; text: "W"; font.pixelSize: 44; font.bold: true; color: "white" }
        }

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Werlist99 OS 1.0 \"Atlas\""
            color: "#F5F5F5"
            font.pixelSize: 18
            font.bold: true
        }

        Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Debian 12 (Bookworm)"
            color: "#8CCEF7"
        }

        Button {
            anchors.horizontalCenter: parent.horizontalCenter
            text: qsTr("System Info")
            onClicked: sysProc.start()
        }
    }
}