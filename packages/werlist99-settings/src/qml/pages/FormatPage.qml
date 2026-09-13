import QtQuick
import QtQuick.Controls

Page {
    title: qsTr("Format Mode")

    Rectangle {
        anchors.centerIn: parent
        width: 480
        color: "#2A2A2A"
        radius: 12

        Column {
            anchors.fill: parent
            anchors.margins: 24
            spacing: 12

            Label {
                text: qsTr("⚠️ WARNING - Format Mode deletes EVERYTHING")
                color: "#E53935"
                font.bold: true
                font.pixelSize: 15
            }

            Label {
                text: "• All files in /home\n• All installed apps\n• All settings\n• All personal data"
                color: "#F5F5F5"
            }

            Label {
                text: "✅ Will keep:\n• Base system\n• First-install snapshot"
                color: "#4CAF50"
            }

            TextField {
                id: formatPass
                width: parent.width
                echoMode: TextInput.Password
                placeholderText: qsTr("Format Password")
                color: "#F5F5F5"
            }

            Row { spacing: 8
                Button {
                    text: qsTr("Set new Format Password")
                    onClicked: {
                        if (formatPass.text.length > 0) {
                            console.log("SET " + formatPass.text) // backend: D-Bus org.werlist99.Settings
                        }
                    }
                }
                Button { text: qsTr("How to use")
                    onClicked: console.log("1) Reboot + Shift → GRUB  2) Format & Reset  3) password  4) password+a") }
            }
        }
    }
}