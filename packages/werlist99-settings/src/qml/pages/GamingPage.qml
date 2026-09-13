import QtQuick
import QtQuick.Controls
import QtCore

Page {
    title: qsTr("Gaming Mode")

    Process { id: gameProc }

    Column {
        anchors.centerIn: parent
        spacing: 16
        width: 420

        Label { text: qsTr("Enable Gaming Mode"); color: "#F5F5F5"; font.bold: true }

        RadioButton { id: autoMode; checked: true;  text: qsTr("Auto (when game detected)") }
        RadioButton { id: manualMode;               text: qsTr("Manual") }
        RadioButton { id: offMode;                  text: qsTr("Off") }

        Row { spacing: 8
            CheckBox { text: qsTr("CPU Performance Governor"); checked: true }
            CheckBox { text: qsTr("Kill background apps");     checked: true }
            CheckBox { text: qsTr("Disable animations");       checked: true }
            CheckBox { text: qsTr("Show FPS overlay");         checked: true }
        }

        Row { spacing: 8
            Button { text: qsTr("Gaming Mode ON")
                onClicked: runMode("on") }
            Button { text: qsTr("Gaming Mode OFF")
                onClicked: runMode("off") }
            Button { text: qsTr("Status")
                onClicked: runMode("status") }
        }

        Label { id: statusLabel; text: ""; color: "#8CCEF7" }
    }

    function runMode(arg) {
        gameProc.command = ["werlist99-mode", "gaming", arg]
        gameProc.start()
        statusLabel.text = "running: werlist99-mode gaming " + arg
    }
}