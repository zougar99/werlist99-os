QT += quick quickcontrols2
CONFIG += c++17
TARGET = werlist99-settings
TEMPLATE = app
SOURCES += main.cpp \
           systemactions.cpp \
           settingstheme.cpp
HEADERS += systemactions.h \
           settingstheme.h
RESOURCES += qml.qrc
