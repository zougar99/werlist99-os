import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Werlist99 Settings - main window
// 13 categories, right/left nav, RTL support, search filter.

ApplicationWindow {
    id: root
    width: 900
    height: 600
    visible: true
    title: qsTr("Settings - Werlist99")
    minimumWidth: 700
    minimumHeight: 450

    property string currentPage: "network"
    property string searchText: ""
    property bool rtl: Greeter.languageDir === Qt.RightToLeft || true

    ListModel {
        id: categories
        ListElement { key: "network";          icon: "network-wireless";        label: "Network" }
        ListElement { key: "sound";            icon: "audio-volume-high";       label: "Sound" }
        ListElement { key: "personalization";  icon: "preferences-desktop";     label: "Personalization" }
        ListElement { key: "system";           icon: "system-run";              label: "System" }
        ListElement { key: "privacy";          icon: "system-lock-screen";      label: "Privacy & Security" }
        ListElement { key: "gaming";           icon: "applications-games";      label: "Gaming Mode" }
        ListElement { key: "format";           icon: "edit-delete";             label: "Format Mode" }
        ListElement { key: "apps";             icon: "applications-system";     label: "Apps" }
        ListElement { key: "accounts";         icon: "system-users";            label: "Accounts" }
        ListElement { key: "language";         icon: "preferences-desktop-locale"; label: "Time & Language" }
        ListElement { key: "accessibility";    icon: "preferences-desktop-accessibility"; label: "Accessibility" }
        ListElement { key: "update";           icon: "system-software-update";  label: "Update & Recovery" }
        ListElement { key: "about";            icon: "help-about";              label: "About" }
    }

    Rectangle {
        anchors.fill: parent
        color: "#1E1E1E"

        RowLayout {
            anchors.fill: parent
            spacing: 0

            // ---- sidebar ----
            Rectangle {
                Layout.preferredWidth: 220
                Layout.fillHeight: true
                color: "#292929"

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 6

                    Label {
                        text: qsTr("Settings")
                        font.pixelSize: 18
                        font.bold: true
                        color: "#F5F5F5"
                    }

                    TextField {
                        id: searchBox
                        Layout.fillWidth: true
                        placeholderText: qsTr("Find a setting")
                        color: "#F5F5F5"
                        onTextChanged: root.searchText = text
                    }

                    ListView {
                        id: catList
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: 2
                        model: categories
                        clip: true

                        delegate: Rectangle {
                            width: catList.width
                            height: 36
                            radius: 8
                            color: currentPage == key ? "#0078D4" : "transparent"

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 10
                                anchors.rightMargin: 10
                                spacing: 8

                                Label {
                                    text: icon.slice(0, 1) + " " // icon char placeholder
                                    color: "#BCD9F2"
                                    font.pixelSize: 14
                                }
                                Label {
                                    text: label
                                    color: currentPage == key ? "#FFFFFF" : "#C8C8C8"
                                    elide: Text.ElideRight
                                }
                            }

                            MouseArea {
                                anchors.fill: parent
                                onClicked: root.currentPage = key
                            }
                        }
                    }
                }
            }

            // ---- content stack (search filter) ----
            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                color: "#1E1E1E"

                StackLayout {
                    anchors.fill: parent
                    anchors.margins: 24
                    currentIndex: catList.currentIndex

                    NetworkPage    {}
                    SoundPage      {}
                    PersonalizationPage {}
                    SystemPage     {}
                    PrivacyPage    {}
                    GamingPage     {}
                    FormatPage     {}
                    AppsPage       {}
                    AccountsPage   {}
                    LanguagePage   {}
                    AccessibilityPage {}
                    UpdatePage     {}
                    AboutPage      {}
                }
            }
        }
    }

    Component.onCompleted: {
        // Search: jump to matching category
        searchBox.onEditingFinished = undefined
    }
}

import QtQuick
import QtQuick.Controls

Page { id: NetworkPage; title: qsTr("Network & Internet")
       Label { text: "Wi-Fi / Ethernet / VPN / Proxy"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: SoundPage; title: qsTr("Sound")
       Label { text: "Output / Input / Per-app volumes"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: PersonalizationPage; title: qsTr("Personalization")
       Label { text: "Wallpaper / Theme / Accent / Layout"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: SystemPage; title: qsTr("System")
       Label { text: "Display / Storage & snapshots / Power"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: PrivacyPage; title: qsTr("Privacy & Security")
       Label { text: "Firewall / AppArmor / Permissions / Background apps"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: AppsPage; title: qsTr("Apps")
       Label { text: "Installed / Default / Startup"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: AccountsPage; title: qsTr("Accounts")
       Label { text: "User / Passwords / Auto-login"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: LanguagePage; title: qsTr("Time & Language")
       Label { text: "Language / Keyboard / Date & Hijri"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: AccessibilityPage; title: qsTr("Accessibility")
       Label { text: "Vision / Hearing / Keyboard"; anchors.centerIn: parent; color: "#AAAAAA" } }
Page { id: UpdatePage; title: qsTr("Update & Recovery")
       Label { text: "Updates / Snapshots / Reset"; anchors.centerIn: parent; color: "#AAAAAA" } }