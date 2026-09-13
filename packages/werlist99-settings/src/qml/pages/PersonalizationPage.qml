import QtQuick
import QtQuick.Controls
import QtCore

Page {
    title: qsTr("Personalization")

    Process {
        id: layoutProc
        command: ["werlist99-layout", "set", "hybrid"]
    }

    Column {
        anchors.centerIn: parent
        spacing: 16

        Label { text: qsTr("Layout Preset"); color: "#F5F5F5"; font.bold: true; font.pixelSize: 15 }

        Row { spacing: 8
            Repeater {
                model: [
                    { name: "hybrid",     label: "Hybrid" },
                    { name: "windows11",  label: "Windows 11" },
                    { name: "macos",       label: "macOS" },
                    { name: "minimal",    label: "Minimal" },
                    { name: "gaming",      label: "Gaming" }
                ]
                Button {
                    required property string name
                    required property string label
                    text: label
                    onClicked: {
                        layoutProc.command = ["werlist99-layout", "set", name]
                        layoutProc.start()
                    }
                }
            }
        }

        Label { text: qsTr("Theme"); color: "#F5F5F5"; font.bold: true; font.pixelSize: 15 }
        Row { spacing: 12
            Button { text: qsTr("Dark") }
            Button { text: qsTr("Light") }
            Button { text: qsTr("Auto") }
        }

        Label { text: qsTr("Window Buttons"); color: "#F5F5F5"; font.bold: true; font.pixelSize: 15 }
        Row { spacing: 12
            Button { text: qsTr("Left (macOS)") }
            Button { text: qsTr("Right (Windows)") }
        }
    }
}