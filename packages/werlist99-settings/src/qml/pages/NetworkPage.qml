import QtQuick
import QtQuick.Controls

Page {
    title: qsTr("Network & Internet")

    Column {
        anchors.centerIn: parent
        spacing: 8

        Label { text: qsTr("Wi-Fi / Ethernet / VPN / Proxy");  color: "#AAAAAA" }
        Button { text: qsTr("Open Wi-Fi settings"); onClicked: Qt.openUrlExternally("nm-connection-editor") }
    }
}