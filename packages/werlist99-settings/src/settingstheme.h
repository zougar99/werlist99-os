#pragma once

#include <QColor>
#include <QObject>
#include <QString>

class SettingsTheme final : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString mode READ mode WRITE setMode NOTIFY modeChanged)
    Q_PROPERTY(bool dark READ dark NOTIFY paletteChanged)
    Q_PROPERTY(bool rightToLeft READ rightToLeft CONSTANT)
    Q_PROPERTY(QColor background READ background NOTIFY paletteChanged)
    Q_PROPERTY(QColor sidebar READ sidebar NOTIFY paletteChanged)
    Q_PROPERTY(QColor surface READ surface NOTIFY paletteChanged)
    Q_PROPERTY(QColor surfaceAlt READ surfaceAlt NOTIFY paletteChanged)
    Q_PROPERTY(QColor text READ text NOTIFY paletteChanged)
    Q_PROPERTY(QColor mutedText READ mutedText NOTIFY paletteChanged)
    Q_PROPERTY(QColor border READ border NOTIFY paletteChanged)
    Q_PROPERTY(QColor accent READ accent NOTIFY paletteChanged)
    Q_PROPERTY(QColor selection READ selection NOTIFY paletteChanged)
    Q_PROPERTY(QColor danger READ danger NOTIFY paletteChanged)

public:
    explicit SettingsTheme(QObject *parent = nullptr);

    QString mode() const;
    bool dark() const;
    bool rightToLeft() const;
    QColor background() const;
    QColor sidebar() const;
    QColor surface() const;
    QColor surfaceAlt() const;
    QColor text() const;
    QColor mutedText() const;
    QColor border() const;
    QColor accent() const;
    QColor selection() const;
    QColor danger() const;

    void setMode(const QString &mode);

signals:
    void modeChanged();
    void paletteChanged();

private:
    static QString readMode();
    static bool systemPrefersDark();

    QString mode_;
    bool systemDark_ = false;
    bool dark_ = false;
};
