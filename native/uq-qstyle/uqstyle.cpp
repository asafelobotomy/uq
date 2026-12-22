#include "uqstyle.h"

#include "uqtheme.h"

#include <QAbstractButton>
#include <QAbstractSlider>
#include <QAbstractSpinBox>
#include <QApplication>
#include <QComboBox>
#include <QEvent>
#include <QLineEdit>
#include <QMenu>
#include <QPixmapCache>
#include <QStyleFactory>
#include <QTabBar>
#include <QWidget>

#include <cmath>

namespace uqstyle {

namespace {
const char translucentByUs[] = "_uq_style_translucent";

QColor colour(const QVariantMap &colors, const char *key)
{
    return QColor(colors.value(QLatin1String(key)).toString());
}
} // namespace

QColor mix(const QColor &a, const QColor &b, qreal t)
{
    const auto lerp = [t](qreal x, qreal y) { return x + (y - x) * t; };
    return QColor::fromRgbF(float(lerp(a.redF(), b.redF())), float(lerp(a.greenF(), b.greenF())),
                            float(lerp(a.blueF(), b.blueF())), float(lerp(a.alphaF(), b.alphaF())));
}

qreal contrast(const QColor &a, const QColor &b)
{
    const auto lum = [](const QColor &c) {
        const auto lin = [](qreal v) { return v <= 0.03928 ? v / 12.92 : std::pow((v + 0.055) / 1.055, 2.4); };
        return 0.2126 * lin(c.redF()) + 0.7152 * lin(c.greenF()) + 0.0722 * lin(c.blueF());
    };
    const qreal x = lum(a), y = lum(b);
    return (qMax(x, y) + 0.05) / (qMin(x, y) + 0.05);
}

QColor controlFrame(const QPalette &palette)
{
    const QColor mid = palette.color(QPalette::Mid), text = palette.color(QPalette::Text);
    const QColor window = palette.color(QPalette::Window), base = palette.color(QPalette::Base);
    for (int step = 0; step <= 10; ++step) {
        const QColor c = mix(mid, text, step / 10.0);
        if (contrast(c, window) >= 3.0 && contrast(c, base) >= 3.0)
            return c;
    }
    return text;
}

Look lookFromTokens(const QVariantMap &tokens)
{
    Look l;
    if (!tokens.value(QStringLiteral("present")).toBool())
        return l;
    const QVariantMap c = tokens.value(QStringLiteral("colors")).toMap();
    l.present = true;
    l.dark = tokens.value(QStringLiteral("variant")).toString() != QLatin1String("light");
    l.bg = colour(c, "bg");
    l.surface = colour(c, "surface");
    l.surfaceAlt = colour(c, "surface_alt");
    l.overlay = colour(c, "overlay");
    l.text = colour(c, "text");
    l.textMuted = colour(c, "text_muted");
    l.accent = colour(c, "accent");
    l.accentText = colour(c, "accent_text");
    l.border = colour(c, "border");
    l.error = colour(c, "error");
    l.radius = tokens.value(QStringLiteral("radius"), 8).toInt();
    l.borderWidth = tokens.value(QStringLiteral("borderWidth"), 1).toInt();
    const QVariantMap bar = tokens.value(QStringLiteral("scrollbar")).toMap();
    l.scrollSize = bar.value(QStringLiteral("size"), 4).toInt();
    l.scrollAutoHide = bar.value(QStringLiteral("autoHide")).toBool();
    return l;
}

QPalette paletteFor(const Look &l, const QPalette &base)
{
    if (!l.present)
        return base;
    QPalette p = base;
    const auto all = [&p](QPalette::ColorRole role, const QColor &c) { p.setColor(role, c); };
    all(QPalette::Window, l.bg);
    all(QPalette::WindowText, l.text);
    all(QPalette::Base, l.surface);
    all(QPalette::AlternateBase, l.surfaceAlt);
    all(QPalette::Text, l.text);
    all(QPalette::Button, l.surfaceAlt);
    all(QPalette::ButtonText, l.text);
    all(QPalette::Highlight, l.accent);
    all(QPalette::HighlightedText, l.accentText);
    all(QPalette::ToolTipBase, l.surfaceAlt);
    all(QPalette::ToolTipText, l.text);
    all(QPalette::Link, l.accent);
    all(QPalette::LinkVisited, l.accent);
    all(QPalette::BrightText, l.error);
    all(QPalette::PlaceholderText, l.textMuted);
#if QT_VERSION >= QT_VERSION_CHECK(6, 6, 0)
    all(QPalette::Accent, l.accent);
#endif
    // The shades Fusion draws frames, separators and bevels with: uQ's border colour.
    all(QPalette::Light, l.overlay);
    all(QPalette::Midlight, mix(l.surfaceAlt, l.border, 0.5));
    all(QPalette::Mid, l.border);
    all(QPalette::Dark, l.dark ? l.border.darker(140) : l.border.darker(120));
    all(QPalette::Shadow, QColor(0, 0, 0, l.dark ? 160 : 90));
    for (const auto role : {QPalette::WindowText, QPalette::Text, QPalette::ButtonText})
        p.setColor(QPalette::Disabled, role, l.textMuted);
    p.setColor(QPalette::Disabled, QPalette::Highlight, mix(l.accent, l.bg, 0.5));
    p.setColor(QPalette::Disabled, QPalette::Button, mix(l.surfaceAlt, l.bg, 0.5));
    p.setColor(QPalette::Disabled, QPalette::Base, mix(l.surface, l.bg, 0.5));
    return p;
}

Style::Style(const QString &tokensPath)
    : QProxyStyle(QStyleFactory::create(QStringLiteral("Fusion"))),
      m_path(tokensPath.isEmpty() ? uqtheme::tokensPath("UQ_QSTYLE_TOKENS") : tokensPath)
{
    setObjectName(QStringLiteral("uq"));
    m_look = lookFromTokens(uqtheme::load(m_path));
    m_palette = paletteFor(m_look, baseStyle()->standardPalette());
}

Style::~Style() = default;

QPalette Style::standardPalette() const
{
    return m_palette;
}

void Style::polish(QPalette &palette)
{
    QProxyStyle::polish(palette);
    palette = paletteFor(m_look, palette);
}

void Style::polish(QApplication *app)
{
    QProxyStyle::polish(app);
    if (m_watcher)
        return;
    m_watcher = new uqtheme::Watcher(m_path, this);
    connect(m_watcher, &uqtheme::Watcher::tokensChanged, this, [this] {
        setTokens(m_watcher->tokens());
    });
}

void Style::unpolish(QApplication *app)
{
    delete m_watcher;
    QProxyStyle::unpolish(app);
}

void Style::setTokens(const QVariantMap &tokens)
{
    const Look was = m_look;
    m_look = lookFromTokens(tokens);
    m_palette = paletteFor(m_look, baseStyle()->standardPalette());
    if (QApplication::style() == this && m_look.present)
        QApplication::setPalette(paletteFor(m_look, QApplication::palette()));
    repolishAll();
    if (was.scrollSize != m_look.scrollSize || was.scrollAutoHide != m_look.scrollAutoHide)
        refreshQuickBars();
    emit lookChanged();
}

void Style::repolishAll()
{
    // Fusion caches drawn combo boxes and spin boxes by state and palette, not by corner radius.
    QPixmapCache::clear();
    for (QWidget *w : QApplication::allWidgets()) {
        if (w->style() != this)
            continue;
        QEvent change(QEvent::StyleChange);
        QCoreApplication::sendEvent(w, &change);
        w->update();
    }
}

void Style::polish(QWidget *widget)
{
    QProxyStyle::polish(widget);
    if (qobject_cast<QAbstractButton *>(widget) || qobject_cast<QComboBox *>(widget)
        || qobject_cast<QAbstractSpinBox *>(widget) || qobject_cast<QAbstractSlider *>(widget)
        || qobject_cast<QTabBar *>(widget) || qobject_cast<QLineEdit *>(widget)) {
        widget->setAttribute(Qt::WA_Hover);
    }
    // Rounded menus need a see-through window, which can only be asked for before it exists.
    if (qobject_cast<QMenu *>(widget) && !widget->testAttribute(Qt::WA_WState_Created)
        && !widget->testAttribute(Qt::WA_TranslucentBackground)) {
        widget->setAttribute(Qt::WA_TranslucentBackground);
        widget->setProperty(translucentByUs, true);
    }
}

void Style::unpolish(QWidget *widget)
{
    if (widget->property(translucentByUs).toBool()) {
        widget->setAttribute(Qt::WA_TranslucentBackground, false);
        widget->setProperty(translucentByUs, QVariant());
    }
    QProxyStyle::unpolish(widget);
}

int Style::radiusFor(const QRect &r) const
{
    // A quarter of the short side: the theme's window radius would make a text field a pill.
    return qBound(0, m_look.present ? m_look.radius : 4, qMin(r.width(), r.height()) / 4);
}

QRect Style::subElementRect(SubElement element, const QStyleOption *option, const QWidget *widget) const
{
    const QRect r = QProxyStyle::subElementRect(element, option, widget);
    if (element == SE_LineEditContents)
        return r.adjusted(4, 0, -4, 0);
    return r;
}

QSize Style::sizeFromContents(ContentsType type, const QStyleOption *option, const QSize &size,
                              const QWidget *widget) const
{
    QSize s = QProxyStyle::sizeFromContents(type, option, size, widget);
    switch (type) {
    case CT_LineEdit:
    case CT_ComboBox:
    case CT_SpinBox:
    case CT_PushButton:
        s.setHeight(qMax(s.height() + 4, 30));
        break;
    default:
        break;
    }
    return s;
}

int Style::pixelMetric(PixelMetric metric, const QStyleOption *option, const QWidget *widget) const
{
    switch (metric) {
    case PM_ScrollBarExtent:
        return m_look.scrollSize + 4; // the handle and 2 px each side
    case PM_ScrollBarSliderMin:
        return 32;
    case PM_MenuPanelWidth:
        return 1;
    case PM_MenuHMargin:
    case PM_MenuVMargin:
        return 4;
    case PM_ToolTipLabelFrameWidth:
        return 4;
    case PM_IndicatorWidth:
    case PM_IndicatorHeight:
    case PM_ExclusiveIndicatorWidth:
    case PM_ExclusiveIndicatorHeight:
        return 16;
    case PM_SliderThickness:
    case PM_SliderControlThickness:
    case PM_SliderLength:
        return 18;
    default:
        return QProxyStyle::pixelMetric(metric, option, widget);
    }
}

int Style::styleHint(StyleHint hint, const QStyleOption *option, const QWidget *widget,
                     QStyleHintReturn *returnData) const
{
    switch (hint) {
    case SH_DialogButtonBox_ButtonsHaveIcons:
        return 0;
    case SH_EtchDisabledText:
    case SH_UnderlineShortcut:
        return 0;
    default:
        return QProxyStyle::styleHint(hint, option, widget, returnData);
    }
}

} // namespace uqstyle
