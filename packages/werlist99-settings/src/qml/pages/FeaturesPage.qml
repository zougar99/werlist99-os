import QtQuick
import QtQuick.Controls
import QtCore

// Werlist99 Settings - Features page (IDEA 1-15)
// Reads/writes status via the werlist99 CLI router (feature scripts).

Page {
    title: qsTr("Werlist99 Features")

    Process { id: featProc; onFinished: statusLabel.text = String(readAllStandardOutput()).trim() }

    Column {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 12

        Label { text: qsTr("Extra Features (IDEA 1-15)"); color: "#F5F5F5"; font.bold: true; font.pixelSize: 18 }

        ListView {
            id: featList
            width: parent.width
            height: 300
            clip: true
            spacing: 6

            model: ListModel {
                ListElement { idn:  1; name: "Child Mode";           cli: "child";        a: "status"; b: "on" }
                ListElement { idn:  2; name: "Focus Mode";           cli: "focus";        a: "status"; b: "stop" }
                ListElement { idn:  3; name: "Phone Integration";    cli: "phone";        a: "list";   b: "list" }
                ListElement { idn:  4; name: "Clipboard History";    cli: "clipboard";    a: "list";   b: "stop" }
                ListElement { idn:  5; name: "Smart Search";         cli: "search";       a: "plugins";b: "plugins" }
                ListElement { idn:  6; name: "Auto Night Mode";      cli: "night";        a: "status"; b: "on" }
                ListElement { idn:  7; name: "Privacy Dashboard";    cli: "privacy";      a: "dashboard"; b: "dashboard" }
                ListElement { idn:  8; name: "Vault Backups";        cli: "vault";        a: "status"; b: "run" }
                ListElement { idn:  9; name: "AI Assistant";         cli: "ask";          a: "status"; b: "status" }
                ListElement { idn: 10; name: "Screen Time";          cli: "screentime";   a: "status"; b: "status" }
                ListElement { idn: 11; name: "Video Wallpaper";      cli: "wallpaper-video"; a: "status"; b: "reset" }
                ListElement { idn: 12; name: "Boot Manager";         cli: "boot";         a: "list";   b: "list" }
                ListElement { idn: 13; name: "App Sandboxing";       cli: "sandbox";      a: "status"; b: "status" }
                ListElement { idn: 14; name: "Touch & Stylus";       cli: "touch";        a: "status"; b: "status" }
                ListElement { idn: 15; name: "Bandwidth Manager";    cli: "bandwidth";    a: "list";   b: "off" }
            }

            delegate: Rectangle {
                required property int idn
                required property string name
                required property string cli
                required property string a
                required property string b
                width: featList.width
                height: 44
                radius: 8
                color: "#2A2A2A"

                Row {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 8

                    Label { text: String(idn).padStart(2, "0"); color: "#8CCEF7"; width: 26; verticalAlignment: Text.AlignVCenter }
                    Label { text: name; color: "#F5F5F5"; width: parent.width - 170; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }

                    Button { text: qsTr("Status"); onClicked: runCli(cli, a) }
                    Button { text: qsTr("Toggle"); onClicked: runCli(cli, b) }
                }
            }
        }

        Label { id: statusLabel; text: ""; color: "#8CCEF7"; wrapMode: Text.Wrap; width: parent.width }
    }

    function runCli(cli, arg) {
        featProc.command = ["/usr/local/bin/werlist99", cli, arg]
        featProc.start()
    }
}