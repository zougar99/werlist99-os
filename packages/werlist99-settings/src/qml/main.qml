import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Werlist99 Settings - main window
// 13 categories, sidebar nav, search filter, RTL-ready.

ApplicationWindow {
    id: root
    width: 900
    height: 600
    visible: true
    title: qsTr("Settings - Werlist99")
    minimumWidth: 700
    minimumHeight: 450
    color: "#1E1E1E"

    property string currentPage: "network"

    ListModel {
        id: categories
        ListElement { key: "network";         icon: "network-wireless";               label: "Network" }
        ListElement { key: "sound";           icon: "audio-volume-high";              label: "Sound" }
        ListElement { key: "personalization"; icon: "preferences-desktop";            label: "Personalization" }
        ListElement { key: "system";          icon: "system-run";                     label: "System" }
        ListElement { key: "privacy";         icon: "system-lock-screen";             label: "Privacy & Security" }
        ListElement { key: "gaming";          icon: "applications-games";             label: "Gaming Mode" }
        ListElement { key: "features";        icon: "preferences-other";              label: "Features" }
        ListElement { key: "format";          icon: "edit-delete";                    label: "Format Mode" }
        ListElement { key: "apps";            icon: "applications-system";            label: "Apps" }
        ListElement { key: "accounts";        icon: "system-users";                   label: "Accounts" }
        ListElement { key: "language";        icon: "preferences-desktop-locale";     label: "Time & Language" }
        ListElement { key: "accessibility";   icon: "preferences-desktop-accessibility"; label: "Accessibility" }
        ListElement { key: "update";          icon: "system-software-update";         label: "Update & Recovery" }
        ListElement { key: "about";           icon: "help-about";                     label: "About" }
    }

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
                    onTextChanged: filterCategories(text)
                }

                ListView {
                    id: catList
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 2
                    model: categories
                    clip: true

                    delegate: Rectangle {
                        required property string key
                        required property string label
                        required property int index
                        width: catList.width
                        height: 36
                        radius: 8
                        color: root.currentPage === key ? "#0078D4" : "transparent"

                        Label {
                            anchors.fill: parent
                            anchors.leftMargin: 10
                            anchors.rightMargin: 10
                            verticalAlignment: Text.AlignVCenter
                            text: label
                            color: root.currentPage === key ? "#FFFFFF" : "#C8C8C8"
                            elide: Text.ElideRight
                        }

                        MouseArea {
                            anchors.fill: parent
                            onClicked: {
                                root.currentPage = key
                                catList.currentIndex = index
                            }
                        }
                    }
                }
            }
        }

        // ---- content ----
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: "#1E1E1E"

            StackLayout {
                anchors.fill: parent
                anchors.margins: 24
                currentIndex: catList.currentIndex

                NetworkPage {}
                SoundPage {}
                PersonalizationPage {}
                SystemPage {}
                PrivacyPage {}
                GamingPage {}
                FeaturesPage {}
                FormatPage {}
                AppsPage {}
                AccountsPage {}
                LanguagePage {}
                AccessibilityPage {}
                UpdatePage {}
                AboutPage {}
            }
        }
    }

    function filterCategories(text) {
        var t = text.toLowerCase()
        for (var i = 0; i < categories.count; i++) {
            var item = categories.get(i)
            catList.itemAtIndex(i).visible =
                t.length === 0 || item.label.toLowerCase().indexOf(t) >= 0
        }
    }
}