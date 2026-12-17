import QtQuick
import QtQuick.Controls

Button {
    id: control

    property bool selected: false

    implicitWidth: Math.max(contentItem.implicitWidth + leftPadding + rightPadding, 86)
    implicitHeight: 36
    leftPadding: 14
    rightPadding: 14
    topPadding: 6
    bottomPadding: 6
    font.pixelSize: 13
    Accessible.name: text

    background: Rectangle {
        radius: 9
        color: !control.enabled ? settingsTheme.surfaceAlt
              : control.selected ? settingsTheme.selection
              : (control.down || control.hovered) ? settingsTheme.surfaceAlt
              : settingsTheme.surface
        border.color: control.activeFocus ? settingsTheme.accent
                      : control.selected ? settingsTheme.selection
                      : settingsTheme.border
        border.width: control.activeFocus ? 2 : 1
    }

    contentItem: Text {
        text: control.text
        font: control.font
        color: !control.enabled ? settingsTheme.mutedText
              : control.selected ? settingsTheme.accent
              : settingsTheme.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        wrapMode: Text.NoWrap
    }
}
