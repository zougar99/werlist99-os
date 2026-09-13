import QtQuick
import QtQuick.Controls

Page { title: qsTr("System")
  Column { anchors.centerIn: parent; spacing: 8
    Label { text: qsTr("Display / Storage & snapshots / Power"); color: "#AAAAAA" }
    Button { text: qsTr("Open snapshots"); onClicked: console.log("backend: snapper list") } } }