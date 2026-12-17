import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: root
    width: 1060
    height: 720
    minimumWidth: 800
    minimumHeight: 560
    visible: true
    title: root.currentLabel + (root.isArabicLocale() ? " — الإعدادات" : qsTr(" — Settings"))
    color: settingsTheme.background

    property string currentPage: "network"
    property string currentModulePath: ""
    property string currentLabel: qsTr("Network")
    property string searchText: ""
    property bool suppressHistory: false
    property var navigationHistory: []
    property int historyPosition: -1
    readonly property int builtInCategoryCount: 14

    ListModel {
        id: categories
        ListElement { key: "network"; icon: "◉"; label: "Network"; description: "Wi-Fi, wired networks, VPN and proxy"; modulePath: "" }
        ListElement { key: "sound"; icon: "♫"; label: "Sound"; description: "Output, input and volume"; modulePath: "" }
        ListElement { key: "personalization"; icon: "◐"; label: "Appearance"; description: "Light and dark mode, desktop layout"; modulePath: "" }
        ListElement { key: "system"; icon: "▣"; label: "System"; description: "Device information and display"; modulePath: "" }
        ListElement { key: "privacy"; icon: "◆"; label: "Privacy & Security"; description: "Privacy dashboard and notifications"; modulePath: "" }
        ListElement { key: "gaming"; icon: "◈"; label: "Gaming Mode"; description: "Gaming status and performance"; modulePath: "" }
        ListElement { key: "format"; icon: "⚠"; label: "Format Mode"; description: "Destructive actions and safety"; modulePath: "" }
        ListElement { key: "apps"; icon: "▧"; label: "Apps"; description: "Installed applications"; modulePath: "" }
        ListElement { key: "accounts"; icon: "●"; label: "Accounts"; description: "Users and login policy"; modulePath: "" }
        ListElement { key: "language"; icon: "A"; label: "Time & Language"; description: "Keyboard, region and clock"; modulePath: "" }
        ListElement { key: "accessibility"; icon: "◌"; label: "Accessibility"; description: "Assistive options and accessible UI"; modulePath: "" }
        ListElement { key: "update"; icon: "↻"; label: "Update & Recovery"; description: "Updates, snapshots and recovery"; modulePath: "" }
        ListElement { key: "tools"; icon: "⌘"; label: "Open-Source Tools"; description: "Open source settings tools and extension modules"; modulePath: "" }
        ListElement { key: "about"; icon: "ⓘ"; label: "About"; description: "Werlist99 OS, licenses and system information"; modulePath: "" }
    }

    Rectangle {
        anchors.fill: parent
        color: settingsTheme.background
        LayoutMirroring.enabled: settingsTheme.rightToLeft
        LayoutMirroring.childrenInherit: true

        RowLayout {
            anchors.fill: parent
            spacing: 0

            Rectangle {
                id: sidebar
                Layout.preferredWidth: 252
                Layout.minimumWidth: 218
                Layout.fillHeight: true
                color: settingsTheme.sidebar

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 14
                    spacing: 12

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10
                        Rectangle {
                            Layout.preferredWidth: 34
                            Layout.preferredHeight: 34
                            radius: 11
                            color: settingsTheme.accent
                            Label {
                                anchors.centerIn: parent
                                text: "W"
                                color: "#FFFFFF"
                                font.pixelSize: 17
                                font.bold: true
                            }
                        }
                        Label {
                            text: root.isArabicLocale() ? "الإعدادات" : qsTr("Settings")
                            color: settingsTheme.text
                            font.pixelSize: 22
                            font.bold: true
                            Layout.fillWidth: true
                        }
                    }

                    TextField {
                        id: searchBox
                        Layout.fillWidth: true
                        implicitHeight: 36
                        placeholderText: root.isArabicLocale() ? "ابحث في الإعدادات" : qsTr("Search settings")
                        selectByMouse: true
                        Accessible.name: root.isArabicLocale() ? "البحث في فئات الإعدادات" : qsTr("Search Settings categories")
                        color: settingsTheme.text
                        placeholderTextColor: settingsTheme.mutedText
                        onTextChanged: root.filterCategories(text)
                        background: Rectangle {
                            radius: 10
                            color: settingsTheme.surface
                            border.color: searchBox.activeFocus ? settingsTheme.accent : settingsTheme.border
                            border.width: searchBox.activeFocus ? 2 : 1
                        }
                    }

                    ListView {
                        id: categoryList
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        model: categories
                        currentIndex: 0
                        spacing: 4
                        clip: true
                        keyNavigationEnabled: true
                        focus: true
                        Accessible.name: qsTr("Settings categories")
                        ScrollBar.vertical: ScrollBar { }

                        onCurrentIndexChanged: {
                            root.applyCurrentIndex(currentIndex)
                            if (!root.suppressHistory)
                                root.recordCurrentPage()
                        }

                        delegate: Item {
                            id: categoryItem
                            required property string key
                            required property string icon
                            required property string label
                            required property string description
                            required property int index

                            width: categoryList.width
                            height: root.matches(label, description, key) ? 39 : 0
                            visible: height > 0
                            Accessible.name: root.localizedLabel(key, label)
                            Accessible.description: description

                            Rectangle {
                                anchors.fill: parent
                                radius: 9
                                color: root.currentPage === categoryItem.key
                                       ? settingsTheme.selection : "transparent"
                            }

                            RowLayout {
                                anchors.fill: parent
                                anchors.leftMargin: 9
                                anchors.rightMargin: 9
                                spacing: 9

                                Label {
                                    text: categoryItem.icon
                                    color: root.currentPage === categoryItem.key
                                           ? settingsTheme.accent : settingsTheme.mutedText
                                    font.pixelSize: 16
                                    horizontalAlignment: Text.AlignHCenter
                                    Layout.preferredWidth: 21
                                }

                                Label {
                                    text: root.localizedLabel(categoryItem.key, categoryItem.label)
                                    color: root.currentPage === categoryItem.key
                                           ? settingsTheme.accent : settingsTheme.text
                                    font.pixelSize: 13
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                            }

                            MouseArea {
                                anchors.fill: parent
                                enabled: categoryItem.visible
                                acceptedButtons: Qt.LeftButton
                                onClicked: root.selectCategory(categoryItem.index, true)
                            }
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 1
                        color: settingsTheme.border
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2
                        Label {
                            text: root.isArabicLocale() ? "نظام Werlist99" : qsTr("Werlist99 OS")
                            color: settingsTheme.text
                            font.pixelSize: 12
                            font.bold: true
                        }
                        Label {
                            text: root.isArabicLocale() ? "مفتوح المصدر · Arch Linux" : qsTr("Open source · Arch Linux")
                            color: settingsTheme.mutedText
                            font.pixelSize: 11
                        }
                    }
                }
            }

            Rectangle {
                Layout.fillWidth: true
                Layout.fillHeight: true
                color: settingsTheme.background

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 0

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 62
                        Layout.leftMargin: 22
                        Layout.rightMargin: 22
                        spacing: 8

                        ToolButton {
                            id: backButton
                            text: root.isArabicLocale() ? "›" : "‹"
                            enabled: root.historyPosition > 0
                            Accessible.name: root.isArabicLocale() ? "رجوع" : qsTr("Back")
                            font.pixelSize: 29
                            onClicked: root.goHistory(-1)
                            background: Rectangle {
                                radius: 9
                                color: backButton.down ? settingsTheme.surfaceAlt : "transparent"
                            }
                            contentItem: Text {
                                text: backButton.text
                                font: backButton.font
                                color: backButton.enabled ? settingsTheme.text : settingsTheme.mutedText
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                            }
                        }

                        ToolButton {
                            id: forwardButton
                            text: root.isArabicLocale() ? "‹" : "›"
                            enabled: root.historyPosition >= 0
                                     && root.historyPosition < root.navigationHistory.length - 1
                            Accessible.name: root.isArabicLocale() ? "تقدم" : qsTr("Forward")
                            font.pixelSize: 29
                            onClicked: root.goHistory(1)
                            background: Rectangle {
                                radius: 9
                                color: forwardButton.down ? settingsTheme.surfaceAlt : "transparent"
                            }
                            contentItem: Text {
                                text: forwardButton.text
                                font: forwardButton.font
                                color: forwardButton.enabled ? settingsTheme.text : settingsTheme.mutedText
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                            }
                        }

                        Label {
                            text: root.currentLabel
                            color: settingsTheme.text
                            font.pixelSize: 22
                            font.bold: true
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                            Layout.leftMargin: 8
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: 1
                        color: settingsTheme.border
                    }

                    Item {
                        id: pageHost
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.margins: 24

                        Loader {
                            id: builtInPageLoader
                            anchors.fill: parent
                            active: root.currentModulePath.length === 0 && root.hasMatch()
                            sourceComponent: root.componentForPage(root.currentPage)
                        }

                        Loader {
                            id: modulePageLoader
                            anchors.fill: parent
                            active: root.currentModulePath.length > 0 && root.hasMatch()
                            source: active ? root.currentModulePath : ""
                            asynchronous: false
                        }

                        Label {
                            anchors.centerIn: parent
                            visible: root.searchText.trim().length > 0 && !root.hasMatch()
                            text: qsTr("No matching settings")
                            color: settingsTheme.mutedText
                            font.pixelSize: 16
                        }

                        Label {
                            anchors.centerIn: parent
                            visible: root.currentModulePath.length > 0
                                     && modulePageLoader.status === Loader.Error
                            text: qsTr("This module could not be loaded. Check its QML file and imports, then refresh the module list.")
                            color: settingsTheme.mutedText
                            wrapMode: Text.Wrap
                            horizontalAlignment: Text.AlignHCenter
                            width: Math.min(parent.width - 32, 480)
                        }
                    }
                }
            }
        }
    }

    Connections {
        target: systemActions
        function onSettingsModulesChanged() {
            root.syncModuleCategories()
        }
    }

    Component.onCompleted: {
        syncModuleCategories()
        applyCurrentIndex(categoryList.currentIndex)
        recordCurrentPage()
    }

    function componentForPage(key) {
        switch (key) {
        case "network": return networkPageComponent
        case "sound": return soundPageComponent
        case "personalization": return personalizationPageComponent
        case "system": return systemPageComponent
        case "privacy": return privacyPageComponent
        case "gaming": return gamingPageComponent
        case "format": return formatPageComponent
        case "apps": return appsPageComponent
        case "accounts": return accountsPageComponent
        case "language": return languagePageComponent
        case "accessibility": return accessibilityPageComponent
        case "update": return updatePageComponent
        case "tools": return toolsPageComponent
        case "about": return aboutPageComponent
        default: return networkPageComponent
        }
    }

    function applyCurrentIndex(index) {
        if (index < 0 || index >= categories.count)
            return
        const item = categories.get(index)
        currentPage = item.key
        currentLabel = localizedLabel(item.key, item.label)
        currentModulePath = item.modulePath || ""
    }

    function selectCategory(index, record) {
        if (index < 0 || index >= categories.count)
            return
        const previousSuppress = suppressHistory
        suppressHistory = suppressHistory || !record
        categoryList.currentIndex = index
        applyCurrentIndex(index)
        suppressHistory = previousSuppress
        if (record && !previousSuppress)
            recordCurrentPage()
    }

    function recordCurrentPage() {
        if (!currentPage)
            return
        if (historyPosition >= 0 && navigationHistory[historyPosition] === currentPage)
            return
        let nextHistory = navigationHistory.slice(0, historyPosition + 1)
        nextHistory.push(currentPage)
        navigationHistory = nextHistory
        historyPosition = nextHistory.length - 1
    }

    function goHistory(offset) {
        const targetPosition = historyPosition + offset
        if (targetPosition < 0 || targetPosition >= navigationHistory.length)
            return
        const targetKey = navigationHistory[targetPosition]
        let targetIndex = -1
        for (let i = 0; i < categories.count; ++i) {
            if (categories.get(i).key === targetKey) {
                targetIndex = i
                break
            }
        }
        if (targetIndex < 0)
            return
        historyPosition = targetPosition
        selectCategory(targetIndex, false)
    }

    function syncModuleCategories() {
        const selectedKey = currentPage
        const previousSuppress = suppressHistory
        suppressHistory = true
        // Deactivate an open external Loader first so edits to the same entrypoint reload.
        currentModulePath = ""
        while (categories.count > builtInCategoryCount)
            categories.remove(categories.count - 1)

        const modules = systemActions.settingsModules
        for (let i = 0; i < modules.length; ++i) {
            const module = modules[i]
            categories.append({
                key: "module:" + module.id,
                icon: "◇",
                label: module.name,
                description: module.description,
                modulePath: module.entrypoint
            })
        }

        let selectedIndex = -1
        for (let i = 0; i < categories.count; ++i) {
            if (categories.get(i).key === selectedKey) {
                selectedIndex = i
                break
            }
        }
        selectCategory(selectedIndex >= 0 ? selectedIndex : 0, false)
        suppressHistory = previousSuppress
    }

    function matches(label, description, key) {
        const query = searchText.trim().toLowerCase()
        if (query.length === 0)
            return true
        const visibleLabel = localizedLabel(key, label).toLowerCase()
        return label.toLowerCase().indexOf(query) >= 0
                || visibleLabel.indexOf(query) >= 0
                || description.toLowerCase().indexOf(query) >= 0
    }

    function isArabicLocale() {
        return Qt.locale().name.toLowerCase().indexOf("ar") === 0
    }

    function localizedLabel(key, fallback) {
        if (isArabicLocale()) {
            const arabic = {
                network: "الشبكة",
                sound: "الصوت",
                personalization: "المظهر",
                system: "النظام",
                privacy: "الخصوصية والأمان",
                gaming: "وضع الألعاب",
                format: "وضع التهيئة",
                apps: "التطبيقات",
                accounts: "الحسابات",
                language: "الوقت واللغة",
                accessibility: "إمكانية الوصول",
                update: "التحديث والاسترداد",
                tools: "أدوات مفتوحة المصدر",
                about: "حول النظام"
            }
            if (arabic[key] !== undefined)
                return arabic[key]
            return fallback
        }

        switch (key) {
        case "network": return qsTr("Network")
        case "sound": return qsTr("Sound")
        case "personalization": return qsTr("Appearance")
        case "system": return qsTr("System")
        case "privacy": return qsTr("Privacy & Security")
        case "gaming": return qsTr("Gaming Mode")
        case "format": return qsTr("Format Mode")
        case "apps": return qsTr("Apps")
        case "accounts": return qsTr("Accounts")
        case "language": return qsTr("Time & Language")
        case "accessibility": return qsTr("Accessibility")
        case "update": return qsTr("Update & Recovery")
        case "tools": return qsTr("Open-Source Tools")
        case "about": return qsTr("About")
        default: return fallback
        }
    }

    function hasMatch() {
        for (let i = 0; i < categories.count; ++i) {
            const item = categories.get(i)
            if (matches(item.label, item.description, item.key))
                return true
        }
        return false
    }

    function filterCategories(text) {
        searchText = text
        const query = text.trim().toLowerCase()
        if (query.length === 0) {
            selectCategory(0, false)
            return
        }

        for (let i = 0; i < categories.count; ++i) {
            const item = categories.get(i)
            if (matches(item.label, item.description, item.key)) {
                selectCategory(i, false)
                return
            }
        }
    }

    Component { id: networkPageComponent; NetworkPage { } }
    Component { id: soundPageComponent; SoundPage { } }
    Component { id: personalizationPageComponent; PersonalizationPage { } }
    Component { id: systemPageComponent; SystemPage { } }
    Component { id: privacyPageComponent; PrivacyPage { } }
    Component { id: gamingPageComponent; GamingPage { } }
    Component { id: formatPageComponent; FormatPage { } }
    Component { id: appsPageComponent; AppsPage { } }
    Component { id: accountsPageComponent; AccountsPage { } }
    Component { id: languagePageComponent; LanguagePage { } }
    Component { id: accessibilityPageComponent; AccessibilityPage { } }
    Component { id: updatePageComponent; UpdatePage { } }
    Component { id: toolsPageComponent; SettingsToolsPage { } }
    Component { id: aboutPageComponent; AboutPage { } }
}
