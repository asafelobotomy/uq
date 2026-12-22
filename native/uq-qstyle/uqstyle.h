// uQ's Qt Widgets style: Fusion with uQ's colours and shapes, following the theme live.
//
// Every Qt Widgets app on uQ draws with it (QT_STYLE_OVERRIDE, qt6ct's style= and kdeglobals'
// widgetStyle= name it "uq"). The palette, corner radius and border width come from uQ's
// tokens.json (native/uq-theme); without uQ's theme it is plain Fusion.
#pragma once

#include <QColor>
#include <QPalette>
#include <QPointer>
#include <QProxyStyle>
#include <QVariantMap>

namespace uqtheme {
class Watcher;
}

namespace uqstyle {

/// The tokens the style draws with; `present` is false without uQ's theme.
struct Look {
    bool present = false;
    bool dark = true;
    QColor bg, surface, surfaceAlt, overlay, text, textMuted, accent, accentText, border, error;
    int radius = 8;
    int borderWidth = 1;
    /// Scroll bars: the handle's width, and whether they hide while nothing scrolls.
    int scrollSize = 4;
    bool scrollAutoHide = false;
};

/// The look in uq-theme's token map (`uqtheme::parse`).
Look lookFromTokens(const QVariantMap &tokens);

/// The palette uQ's KDE colour scheme and qt6ct palette give for the same tokens
/// (templates/kdecolors.j2, templates/qt6ct.conf.j2), over `base`.
QPalette paletteFor(const Look &look, const QPalette &base);

/// `a` moved `t` (0-1) of the way to `b`.
QColor mix(const QColor &a, const QColor &b, qreal t);

/// The WCAG contrast ratio of two opaque colours (1 to 21).
qreal contrast(const QColor &a, const QColor &b);

/// The outline of a control people act on (button, text field, check box): the palette's Mid
/// (uQ's border colour) moved toward the text colour until it has 3:1 against both the window
/// and the field colour (WCAG's minimum for a control's boundary).
QColor controlFrame(const QPalette &palette);

class Style : public QProxyStyle {
    Q_OBJECT

public:
    /// Reads `tokensPath` (empty: uq-theme's default, or $UQ_QSTYLE_TOKENS when set).
    explicit Style(const QString &tokensPath = QString());
    ~Style() override;

    const Look &look() const { return m_look; }

    QPalette standardPalette() const override;
    void polish(QPalette &palette) override;
    void polish(QApplication *app) override;
    void unpolish(QApplication *app) override;
    void polish(QWidget *widget) override;
    void unpolish(QWidget *widget) override;

    int pixelMetric(PixelMetric metric, const QStyleOption *option = nullptr,
                    const QWidget *widget = nullptr) const override;
    int styleHint(StyleHint hint, const QStyleOption *option = nullptr, const QWidget *widget = nullptr,
                  QStyleHintReturn *returnData = nullptr) const override;
    void drawPrimitive(PrimitiveElement element, const QStyleOption *option, QPainter *painter,
                       const QWidget *widget = nullptr) const override;
    void drawControl(ControlElement element, const QStyleOption *option, QPainter *painter,
                     const QWidget *widget = nullptr) const override;
    void drawComplexControl(ComplexControl control, const QStyleOptionComplex *option, QPainter *painter,
                            const QWidget *widget = nullptr) const override;
    QRect subControlRect(ComplexControl control, const QStyleOptionComplex *option, SubControl sub,
                         const QWidget *widget = nullptr) const override;
    QRect subElementRect(SubElement element, const QStyleOption *option,
                         const QWidget *widget = nullptr) const override;
    QSize sizeFromContents(ContentsType type, const QStyleOption *option, const QSize &size,
                           const QWidget *widget = nullptr) const override;

signals:
    /// The theme changed and every widget was repolished with it.
    void lookChanged();

private:
    void setTokens(const QVariantMap &tokens);
    void repolishAll();
    int radiusFor(const QRect &r) const;
    bool drawButtonPanel(const QStyleOption *option, QPainter *painter, bool flat) const;
    void drawFieldFrame(const QStyleOption *option, QPainter *painter) const;
    void drawIndicator(PrimitiveElement element, const QStyleOption *option, QPainter *painter) const;
    void drawPanel(const QRectF &rect, QPainter *painter, const QColor &fill, const QColor &frame,
                   qreal radius) const;
    bool drawMenuItem(const QStyleOption *option, QPainter *painter, const QWidget *widget) const;
    bool drawTab(const QStyleOption *option, QPainter *painter) const;
    bool drawProgress(ControlElement element, const QStyleOption *option, QPainter *painter) const;
    bool drawScrollBar(const QStyleOptionComplex *option, QPainter *painter) const;
    bool scrollBarResting(const QStyleOptionComplex *option) const;
    void refreshQuickBars();
    bool drawSlider(const QStyleOptionComplex *option, QPainter *painter, const QWidget *widget) const;
    QRect scrollBarRect(const QStyleOptionComplex *option, SubControl sub) const;

    QString m_path;
    QPointer<uqtheme::Watcher> m_watcher;
    Look m_look;
    QPalette m_palette;
    /// The Qt Quick items drawn as scroll bars (qqc2-desktop-style's), to redraw when their
    /// settings change: no widget event reaches them.
    mutable QList<QPointer<QObject>> m_quickBars;
};

} // namespace uqstyle
