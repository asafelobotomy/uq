// The composite parts: push-button labels, tabs, progress bars, scroll bars and sliders.
#include "uqstyle.h"

#include <QPainter>
#include <QDateTime>
#include <QStyleOption>
#include <QTimer>
#include <QWidget>

namespace uqstyle {

bool Style::drawTab(const QStyleOption *option, QPainter *painter) const
{
    const auto *tab = qstyleoption_cast<const QStyleOptionTab *>(option);
    if (!tab)
        return false;
    const QPalette &pal = option->palette;
    const bool selected = option->state & State_Selected;
    const bool hover = (option->state & State_MouseOver) && (option->state & State_Enabled);
    const QColor accent = pal.color(QPalette::Highlight);
    const QRect r = option->rect.adjusted(1, 1, -1, -1);
    if (selected || hover)
        drawPanel(r, painter, mix(pal.color(QPalette::Window), accent, selected ? 0.16 : 0.08), QColor(),
                  qMin(radiusFor(r), 6));
    if (!selected)
        return true;
    // The bar on the side that faces the page.
    QRect bar;
    switch (tab->shape) {
    case QTabBar::RoundedSouth:
    case QTabBar::TriangularSouth:
        bar = QRect(r.left() + 4, r.top(), r.width() - 8, 2);
        break;
    case QTabBar::RoundedWest:
    case QTabBar::TriangularWest:
        bar = QRect(r.right() - 1, r.top() + 4, 2, r.height() - 8);
        break;
    case QTabBar::RoundedEast:
    case QTabBar::TriangularEast:
        bar = QRect(r.left(), r.top() + 4, 2, r.height() - 8);
        break;
    default:
        bar = QRect(r.left() + 4, r.bottom() - 1, r.width() - 8, 2);
        break;
    }
    drawPanel(bar, painter, accent, QColor(), 1);
    return true;
}

bool Style::drawProgress(ControlElement element, const QStyleOption *option, QPainter *painter) const
{
    const auto *bar = qstyleoption_cast<const QStyleOptionProgressBar *>(option);
    if (!bar || !(bar->state & State_Horizontal))
        return false;
    const QPalette &pal = option->palette;
    const QRect r = option->rect;
    const qreal radius = qMin(radiusFor(r), r.height() / 2);
    if (element == CE_ProgressBarGroove) {
        drawPanel(r, painter, pal.color(QPalette::Base), pal.color(QPalette::Mid), radius);
        return true;
    }
    const qint64 range = qint64(bar->maximum) - bar->minimum;
    if (range <= 0)
        return false; // busy: Fusion's moving stripes
    const qreal done = qBound(0.0, qreal(qint64(bar->progress) - bar->minimum) / range, 1.0);
    const int w = qRound(r.width() * done);
    if (w <= 0)
        return true;
    const bool fromRight = (bar->invertedAppearance) != (option->direction == Qt::RightToLeft);
    const QRect fill = fromRight ? QRect(r.right() - w + 1, r.top(), w, r.height()) : QRect(r.left(), r.top(), w, r.height());
    drawPanel(fill, painter, pal.color(QPalette::Highlight), QColor(), qMin(radius, w / 2.0));
    return true;
}

void Style::drawControl(ControlElement element, const QStyleOption *option, QPainter *painter,
                        const QWidget *widget) const
{
    switch (element) {
    case CE_PushButtonLabel:
        if (const auto *b = qstyleoption_cast<const QStyleOptionButton *>(option);
            b && (b->features & QStyleOptionButton::DefaultButton) && (b->state & State_Enabled)) {
            QStyleOptionButton label = *b;
            label.palette.setColor(QPalette::ButtonText, b->palette.color(QPalette::HighlightedText));
            QProxyStyle::drawControl(element, &label, painter, widget);
            return;
        }
        break;
    case CE_MenuItem:
        if (drawMenuItem(option, painter, widget))
            return;
        break;
    case CE_TabBarTabShape:
        if (drawTab(option, painter))
            return;
        break;
    case CE_ProgressBarGroove:
    case CE_ProgressBarContents:
        if (drawProgress(element, option, painter))
            return;
        break;
    default:
        break;
    }
    QProxyStyle::drawControl(element, option, painter, widget);
}

QRect Style::scrollBarRect(const QStyleOptionComplex *option, SubControl sub) const
{
    const auto *sb = qstyleoption_cast<const QStyleOptionSlider *>(option);
    const QRect groove = option->rect;
    if (sub == SC_ScrollBarGroove || !sb)
        return groove;
    if (sub == SC_ScrollBarAddLine || sub == SC_ScrollBarSubLine)
        return {}; // no arrow buttons
    const bool horizontal = sb->orientation == Qt::Horizontal;
    const int length = horizontal ? groove.width() : groove.height();
    const qint64 range = qint64(sb->maximum) - sb->minimum;
    int handle = length;
    if (range > 0) {
        const qint64 page = qMax(1, sb->pageStep);
        handle = int(qMax<qint64>(pixelMetric(PM_ScrollBarSliderMin, option), length * page / (range + page)));
        handle = qMin(handle, length);
    }
    const int start = sliderPositionFromValue(sb->minimum, sb->maximum, sb->sliderPosition, length - handle,
                                              sb->upsideDown);
    QRect r;
    switch (sub) {
    case SC_ScrollBarSlider:
        r = horizontal ? QRect(groove.left() + start, groove.top(), handle, groove.height())
                       : QRect(groove.left(), groove.top() + start, groove.width(), handle);
        break;
    case SC_ScrollBarSubPage:
        r = horizontal ? QRect(groove.left(), groove.top(), start, groove.height())
                       : QRect(groove.left(), groove.top(), groove.width(), start);
        break;
    case SC_ScrollBarAddPage:
        r = horizontal ? QRect(groove.left() + start + handle, groove.top(), length - start - handle, groove.height())
                       : QRect(groove.left(), groove.top() + start + handle, groove.width(), length - start - handle);
        break;
    default:
        return QProxyStyle::subControlRect(CC_ScrollBar, option, sub, nullptr);
    }
    return horizontal ? visualRect(option->direction, groove, r) : r;
}

namespace {

// How long a bar that hides stays after its last move.
constexpr int RestAfterMs = 1000;

// Paint a scroll bar again: a widget, or the item qqc2-desktop-style draws a Qt Quick bar with.
void repaintBar(QObject *bar)
{
    if (auto *w = qobject_cast<QWidget *>(bar))
        w->update();
    else
        QMetaObject::invokeMethod(bar, "updateItem");
}

} // namespace

// With "hide scroll bars when idle" on: whether this one has not moved for a while and the
// pointer isn't on it. The bar's own properties remember its last position and when it moved, so
// widgets and Qt Quick bars (which have no QScrollBar) hide the same way, and keep their room, so
// nothing beside them jumps.
bool Style::scrollBarResting(const QStyleOptionComplex *option) const
{
    const auto *sb = qstyleoption_cast<const QStyleOptionSlider *>(option);
    QObject *bar = option->styleObject;
    if (!m_look.scrollAutoHide || !sb || !bar)
        return false;
    if (option->state & State_Sunken || (option->state & State_MouseOver && option->activeSubControls != SC_None))
        return false;
    static const char Position[] = "_uq_scroll_position", Moved[] = "_uq_scroll_moved";
    const qint64 now = QDateTime::currentMSecsSinceEpoch();
    const QVariant last = bar->property(Position);
    if (last.toInt() != sb->sliderPosition || !last.isValid()) {
        bar->setProperty(Position, sb->sliderPosition);
        // Not on the first paint: a bar that has just appeared hasn't moved.
        if (last.isValid()) {
            bar->setProperty(Moved, now);
            QTimer::singleShot(RestAfterMs + 50, bar, [bar] { repaintBar(bar); });
        }
    }
    return now - bar->property(Moved).toLongLong() >= RestAfterMs;
}

// A Qt Quick bar takes its width once and paints only when it moves: ask for both again.
void Style::refreshQuickBars()
{
    m_quickBars.removeIf([](const QPointer<QObject> &bar) { return !bar; });
    for (const QPointer<QObject> &bar : std::as_const(m_quickBars)) {
        QMetaObject::invokeMethod(bar, "updateSizeHint");
        QMetaObject::invokeMethod(bar, "updateItem");
    }
}

bool Style::drawScrollBar(const QStyleOptionComplex *option, QPainter *painter) const
{
    QObject *item = option->styleObject;
    const bool quick = item && !item->isWidgetType();
    if (quick && !m_quickBars.contains(item)) {
        m_quickBars.removeIf([](const QPointer<QObject> &bar) { return !bar; });
        m_quickBars.append(item);
    }
    const QPalette &pal = option->palette;
    if (!quick) // a QScrollBar paints its whole strip; a Qt Quick page shows through
        painter->fillRect(option->rect, pal.color(QPalette::Window));
    const QRect slider = scrollBarRect(option, SC_ScrollBarSlider);
    if (slider.isEmpty() || !(option->state & State_Enabled) || scrollBarResting(option))
        return true;
    const bool over = (option->activeSubControls & SC_ScrollBarSlider) && (option->state & State_MouseOver);
    const bool down = (option->activeSubControls & SC_ScrollBarSlider) && (option->state & State_Sunken);
    const QColor text = pal.color(QPalette::WindowText);
    QColor fill = mix(pal.color(QPalette::Window), text, over ? 0.65 : 0.45);
    if (down)
        fill = pal.color(QPalette::Highlight);
    const QRectF pill = QRectF(slider).adjusted(2, 2, -2, -2);
    drawPanel(pill, painter, fill, QColor(), qMin(pill.width(), pill.height()) / 2);
    return true;
}

bool Style::drawSlider(const QStyleOptionComplex *option, QPainter *painter, const QWidget *widget) const
{
    const auto *s = qstyleoption_cast<const QStyleOptionSlider *>(option);
    if (!s)
        return false;
    const QPalette &pal = option->palette;
    const bool enabled = option->state & State_Enabled;
    const bool horizontal = s->orientation == Qt::Horizontal;
    const QRect groove = subControlRect(CC_Slider, option, SC_SliderGroove, widget);
    const QRect handle = subControlRect(CC_Slider, option, SC_SliderHandle, widget);
    QColor accent = pal.color(QPalette::Highlight);
    if (!enabled)
        accent = mix(accent, pal.color(QPalette::Window), 0.5);
    if (option->subControls & SC_SliderTickmarks) {
        QStyleOptionSlider ticks = *s;
        ticks.subControls = SC_SliderTickmarks;
        QProxyStyle::drawComplexControl(CC_Slider, &ticks, painter, widget);
    }
    if (option->subControls & SC_SliderGroove) {
        const int t = 4;
        const QRectF track = horizontal
            ? QRectF(groove.left(), groove.center().y() - t / 2.0 + 0.5, groove.width(), t)
            : QRectF(groove.center().x() - t / 2.0 + 0.5, groove.top(), t, groove.height());
        drawPanel(track, painter, pal.color(QPalette::Mid), QColor(), t / 2.0);
        // The part from the minimum to the handle, in the accent colour. upsideDown already
        // includes right-to-left, and is set for a vertical slider whose minimum is at the bottom.
        QRectF done = track;
        const QPointF mid = QRectF(handle).center();
        if (horizontal && s->upsideDown)
            done.setLeft(mid.x());
        else if (horizontal)
            done.setRight(mid.x());
        else if (s->upsideDown)
            done.setTop(mid.y());
        else
            done.setBottom(mid.y());
        drawPanel(done, painter, accent, QColor(), t / 2.0);
    }
    if (option->subControls & SC_SliderHandle) {
        const qreal d = qMin(handle.width(), handle.height()) - 2;
        const QRectF knob(handle.center().x() - d / 2 + 0.5, handle.center().y() - d / 2 + 0.5, d, d);
        const bool over = enabled && (option->activeSubControls & SC_SliderHandle) && (option->state & State_MouseOver);
        QColor fill = pal.color(QPalette::Button);
        if (over || (option->state & State_Sunken))
            fill = mix(fill, accent, 0.3);
        painter->save();
        painter->setRenderHint(QPainter::Antialiasing);
        painter->setPen(QPen(accent, 2));
        painter->setBrush(fill);
        painter->drawEllipse(knob.adjusted(1, 1, -1, -1));
        painter->restore();
        if ((option->state & State_HasFocus) && (option->state & State_KeyboardFocusChange))
            drawPanel(knob.adjusted(-1, -1, 1, 1), painter, QColor(), pal.color(QPalette::Highlight), d / 2 + 1);
    }
    return true;
}

void Style::drawComplexControl(ComplexControl control, const QStyleOptionComplex *option, QPainter *painter,
                               const QWidget *widget) const
{
    if (control == CC_ScrollBar && drawScrollBar(option, painter))
        return;
    if (control == CC_Slider && drawSlider(option, painter, widget))
        return;
    QProxyStyle::drawComplexControl(control, option, painter, widget);
}

QRect Style::subControlRect(ComplexControl control, const QStyleOptionComplex *option, SubControl sub,
                            const QWidget *widget) const
{
    if (control == CC_ScrollBar)
        return scrollBarRect(option, sub);
    return QProxyStyle::subControlRect(control, option, sub, widget);
}

} // namespace uqstyle
