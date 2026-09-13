// Werlist99 OS - Calamares slideshow
import QtQuick 2.15
import calamares.slideshow 1.0

Presentation {
    id: presentation

    Timer {
        interval: 5000
        running: true
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    Slide {
        Image {
            source: "slide1.png"
            anchors.centerIn: parent
            width: 420
            fillMode: Image.PreserveAspectFit
        }
        Text {
            text: "مرحباً في Werlist99 OS"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.verticalCenter
            anchors.topMargin: 40
            font.pixelSize: 32
            color: "white"
        }
        Text {
            text: "نظام خفيف وسريع مبني على Debian"
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.verticalCenter
            anchors.topMargin: 90
            font.pixelSize: 18
            color: "#CCCCCC"
        }
    }

    Slide { text: "🎮 Gaming Mode تلقائي" }
    Slide { text: "🗑️ Format Mode لحذف كل شيء بسرعة" }
    Slide { text: "🎨 5 أوضاع تصميم جاهزة" }
    Slide { text: "⚡ استهلاك RAM أقل من 500 MB" }
    Slide { text: "✅ جاهز للاستخدام!" }
}