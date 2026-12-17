import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Page {
    id: toolsPage
    background: Rectangle { color: settingsTheme.background }
    title: qsTr("Open-Source Tools")

    property var filteredTools: []

    ColumnLayout {
        anchors.fill: parent
        spacing: 10

        Label {
            text: qsTr("Open-source Settings tools")
            color: settingsTheme.text
            font.pixelSize: 19
            font.bold: true
        }

        Label {
            text: qsTr("Browse the curated catalog by package, license and upstream source. Install optional packages from a terminal with werlist99 toolbox install <name>; this UI never requests root access.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        TextField {
            id: toolSearch
            Layout.fillWidth: true
            placeholderText: qsTr("Search tools, packages or licenses")
            selectByMouse: true
            Accessible.name: qsTr("Search open-source Settings tools")
            color: settingsTheme.text
            placeholderTextColor: settingsTheme.mutedText
            onTextChanged: toolsPage.updateFilter()
            background: Rectangle {
                radius: 10
                color: settingsTheme.surface
                border.color: toolSearch.activeFocus ? settingsTheme.accent : settingsTheme.border
                border.width: toolSearch.activeFocus ? 2 : 1
            }
        }

        Label {
            text: qsTr("Package and license details are shown on each card. Source prints the upstream URL; Develop clones the source into ~/werlist99-dev.")
            color: settingsTheme.mutedText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        ListView {
            id: toolList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 9
            model: toolsPage.filteredTools
            Accessible.name: qsTr("Open-source Settings tools catalog")
            ScrollBar.vertical: ScrollBar { }

            delegate: Rectangle {
                id: toolCard
                required property var modelData
                width: toolList.width
                height: 142
                radius: 13
                color: settingsTheme.surface
                border.color: settingsTheme.border

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 12
                    spacing: 6

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Rectangle {
                            Layout.preferredWidth: 34
                            Layout.preferredHeight: 34
                            radius: 10
                            color: settingsTheme.selection
                            Label {
                                anchors.centerIn: parent
                                text: toolCard.modelData.name.length > 0
                                      ? toolCard.modelData.name.substring(0, 1).toUpperCase() : "•"
                                color: settingsTheme.accent
                                font.bold: true
                                font.pixelSize: 16
                            }
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 2
                            Label {
                                text: toolCard.modelData.name
                                color: settingsTheme.text
                                font.pixelSize: 15
                                font.bold: true
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                            Label {
                                text: toolCard.modelData.description
                                color: settingsTheme.mutedText
                                font.pixelSize: 12
                                wrapMode: Text.Wrap
                                maximumLineCount: 2
                                elide: Text.ElideRight
                                Layout.fillWidth: true
                            }
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 5

                        Label {
                            text: qsTr("Package: %1").arg(toolCard.modelData.package)
                            color: settingsTheme.mutedText
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.minimumWidth: 0
                            Layout.maximumWidth: 120
                        }
                        Label {
                            text: qsTr("License: %1").arg(toolCard.modelData.license)
                            color: settingsTheme.mutedText
                            font.pixelSize: 11
                            elide: Text.ElideRight
                            Layout.minimumWidth: 0
                            Layout.maximumWidth: 100
                        }
                        Item { Layout.fillWidth: true }
                        SettingsButton {
                            Layout.minimumWidth: 68
                            text: toolCard.modelData.launcher.length === 0
                                  ? qsTr("CLI tool")
                                  : toolCard.modelData.installed ? qsTr("Open") : qsTr("Not installed")
                            enabled: toolCard.modelData.installed && !systemActions.busy
                            onClicked: systemActions.openSettingsTool(toolCard.modelData.name)
                        }
                        SettingsButton {
                            Layout.minimumWidth: 68
                            text: qsTr("Source")
                            enabled: !systemActions.busy
                            onClicked: systemActions.run(["toolbox", "source", toolCard.modelData.name])
                        }
                        SettingsButton {
                            Layout.minimumWidth: 68
                            text: qsTr("Develop")
                            enabled: !systemActions.busy
                            onClicked: systemActions.run(["toolbox", "develop", toolCard.modelData.name])
                        }
                    }
                }
            }
        }

        Label {
            visible: toolsPage.filteredTools.length === 0
            text: qsTr("No catalog entries match that search.")
            color: settingsTheme.mutedText
            Layout.fillWidth: true
        }

        TextArea {
            Layout.fillWidth: true
            Layout.preferredHeight: systemActions.output.length > 0 ? 112 : 0
            visible: systemActions.output.length > 0 || systemActions.busy
            readOnly: true
            selectByMouse: true
            wrapMode: TextEdit.Wrap
            text: systemActions.busy ? qsTr("Working…") : systemActions.output
            color: settingsTheme.text
            background: Rectangle {
                radius: 10
                color: settingsTheme.surface
                border.color: settingsTheme.border
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 98
            radius: 13
            color: settingsTheme.surface
            border.color: settingsTheme.border

            RowLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 10

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 3
                    Label {
                        text: qsTr("Your Settings modules")
                        color: settingsTheme.text
                        font.bold: true
                    }
                    Label {
                        text: qsTr("%1 module(s) loaded · %2").arg(systemActions.settingsModules.length)
                              .arg(systemActions.settingsModulesDirectory)
                        color: settingsTheme.mutedText
                        font.pixelSize: 11
                        wrapMode: Text.WrapAnywhere
                        Layout.fillWidth: true
                    }
                }
                SettingsButton {
                    text: qsTr("Open folder")
                    onClicked: systemActions.openSettingsModulesDirectory()
                }
                SettingsButton {
                    text: qsTr("Refresh")
                    onClicked: systemActions.refreshSettingsModules()
                }
            }
        }
    }

    Component.onCompleted: updateFilter()

    function updateFilter() {
        const query = toolSearch.text.trim().toLowerCase()
        const catalog = systemActions.settingsTools
        const matches = []
        for (let i = 0; i < catalog.length; ++i) {
            const tool = catalog[i]
            const searchable = (tool.name + " " + tool.package + " " + tool.license + " " + tool.description).toLowerCase()
            if (query.length === 0 || searchable.indexOf(query) >= 0)
                matches.push(tool)
        }
        filteredTools = matches
    }
}
