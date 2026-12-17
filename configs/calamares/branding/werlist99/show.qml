import QtQuick 2.15
import calamares.slideshow 1.0

Presentation
{
    id: presentation

    Timer {
        interval: 7000
        running: true
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    Slide
    {
        Rectangle {
            anchors.fill: parent
            color: "#11111B"

            Column {
                anchors.centerIn: parent
                spacing: 24

                Text {
                    text: qsTr("Welcome to Werlist99")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 40
                    font.weight: Font.Light
                    color: "#CDD6F4"
                }
                Text {
                    text: qsTr("A light and fast personal desktop system built on Arch Linux")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 18
                    color: "#A6ADC8"
                }
            }
        }
    }

    Slide
    {
        Rectangle {
            anchors.fill: parent
            color: "#11111B"

            Column {
                anchors.centerIn: parent
                spacing: 24

                Text {
                    text: qsTr("Gaming Mode")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 36
                    font.weight: Font.Medium
                    color: "#CDD6F4"
                }
                Text {
                    text: qsTr("Detects games automatically and tunes the system for maximum performance.")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 16
                    color: "#A6ADC8"
                    width: 480
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                }
            }
        }
    }

    Slide
    {
        Rectangle {
            anchors.fill: parent
            color: "#11111B"

            Column {
                anchors.centerIn: parent
                spacing: 24

                Text {
                    text: qsTr("5 ready-made layouts")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 36
                    font.weight: Font.Medium
                    color: "#CDD6F4"
                }
                Row {
                    anchors.horizontalCenter: parent.horizontalCenter
                    spacing: 18
                    Repeater {
                        model: [qsTr("Hybrid"), qsTr("Windows 11"), qsTr("macOS"), qsTr("Minimal"), qsTr("Gaming")]
                        Rectangle {
                            width: 140
                            height: 90
                            radius: 8
                            color: "#1E1E2E"
                            border.color: "#313244"
                            border.width: 1
                            Text {
                                anchors.centerIn: parent
                                text: modelData
                                font.pixelSize: 14
                                color: "#CDD6F4"
                            }
                        }
                    }
                }
            }
        }
    }

    Slide
    {
        Rectangle {
            anchors.fill: parent
            color: "#11111B"

            Column {
                anchors.centerIn: parent
                spacing: 22

                Text {
                    text: qsTr("Privacy by design")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 38
                    font.weight: Font.Light
                    color: "#CDD6F4"
                }
                Text {
                    text: qsTr("0%% telemetry · everything local · no forced accounts")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 18
                    color: "#A6E3A1"
                }
            }
        }
    }

    Slide
    {
        Rectangle {
            anchors.fill: parent
            color: "#11111B"

            Column {
                anchors.centerIn: parent
                spacing: 18

                Text {
                    text: qsTr("One last step…")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 38
                    font.weight: Font.Light
                    color: "#CDD6F4"
                }
                Text {
                    text: qsTr("Installation is almost finished.")
                    anchors.horizontalCenter: parent.horizontalCenter
                    font.pixelSize: 16
                    color: "#A6ADC8"
                }
            }
        }
    }
}