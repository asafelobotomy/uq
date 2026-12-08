// The simple parts: buttons, text fields, check boxes, radio buttons, menus, list rows, frames.
#include "uqstyle.h"

#include <QPainter>
#include <QPainterPath>
#include <QStyleOption>
#include <QWidget>

namespace uqstyle {

void Style::drawPanel(const QRectF &rect, QPainter *painter, const QColor &fill, const QColor &frame,
                      qreal radius) const
{
    painter->save();
    painter->setRenderHint(QPainter::Antialiasing, radius > 0);
    painter->setPen(frame.isValid() ? QPen(frame, 1) : Qt::NoPen);
    painter->setBrush(fill.isValid() ? QBrush(fill) : Qt::NoBrush);
    const QRectF r = frame.isValid() ? rect.adjusted(0.5, 0.5, -0.5, -0.5) : rect;
    painter->drawRoundedRect(r, radius, radius);
    painter->restore();
}

bool Style::drawButtonPanel(const QStyleOption *option, QPainter *painter, bool flat) const
{
    const QPalette &pal = option->palette;
    const auto *button = qstyleoption_cast<const QStyleOptionButton *>(option);
    const bool isDefault = button && (button->features & QStyleOptionButton::DefaultButton);
    const bool enabled = option->state & State_Enabled;
    const bool hover = enabled && (option->state & State_MouseOver);
    const bool down = option->state & (State_Sunken | State_On);
    if (flat && !hover && !down)
        return true;
    const QColor accent = pal.color(QPalette::Highlight);
    QColor fill = isDefault ? accent : pal.color(QPalette::Button);
    QColor frame = isDefault ? accent : controlFrame(pal);
    if (down)
        fill = isDefault ? accent.darker(115) : mix(fill, accent, 0.3);
    else if (hover)
        fill = isDefault ? accent.lighter(112) : mix(fill, accent, 0.12);
    if (hover && !isDefault)
        frame = mix(frame, accent, 0.5);
    if (!enabled) {
        fill = mix(fill, pal.color(QPalette::Window), 0.5);
        frame = mix(frame, pal.color(QPalette::Window), 0.5);
    }
    const qreal radius = radiusFor(option->rect);
    drawPanel(option->rect, painter, fill, frame, radius);
    if ((option->state & State_HasFocus) && (option->state & State_KeyboardFocusChange)) {
        const QColor ring = isDefault ? pal.color(QPalette::HighlightedText) : accent;
        drawPanel(QRectF(option->rect).adjusted(1, 1, -1, -1), painter, QColor(), ring, qMax(0.0, radius - 1));
    }
    return true;
}

void Style::drawFieldFrame(const QStyleOption *option, QPainter *painter) const
{
    const QPalette &pal = option->palette;
    const bool enabled = option->state & State_Enabled;
    const bool focus = enabled && (option->state & State_HasFocus);
    const QColor accent = pal.color(QPalette::Highlight);
    QColor frame = controlFrame(pal);
    if (focus)
        frame = accent;
    else if (enabled && (option->state & State_MouseOver))
        frame = mix(frame, accent, 0.4);
    const QColor fill = pal.color(enabled ? QPalette::Active : QPalette::Disabled, QPalette::Base);
    const qreal radius = radiusFor(option->rect);
    drawPanel(option->rect, painter, fill, frame, radius);
    if (focus)
        drawPanel(QRectF(option->rect).adjusted(1, 1, -1, -1), painter, QColor(), accent, qMax(0.0, radius - 1));
}

void Style::drawIndicator(PrimitiveElement element, const QStyleOption *option, QPainter *painter) const
{
    const QPalette &pal = option->palette;
    const bool enabled = option->state & State_Enabled;
    const bool on = option->state & (State_On | State_NoChange);
    const QColor accent = pal.color(QPalette::Highlight);
    QColor fill = on ? accent : pal.color(QPalette::Base);
    QColor frame = on ? accent : controlFrame(pal);
    if (enabled && (option->state & State_MouseOver)) {
        if (on)
            fill = accent.lighter(112);
        else
            frame = mix(frame, accent, 0.6);
    }
    if (!enabled) {
        fill = mix(fill, pal.color(QPalette::Window), 0.5);
        frame = mix(frame, pal.color(QPalette::Window), 0.5);
    }
    const int side = qMin(option->rect.width(), option->rect.height());
    const QRectF box(option->rect.x() + (option->rect.width() - side) / 2.0,
                     option->rect.y() + (option->rect.height() - side) / 2.0, side, side);
    const QColor mark = pal.color(enabled ? QPalette::Active : QPalette::Disabled, QPalette::HighlightedText);
    painter->save();
    painter->setRenderHint(QPainter::Antialiasing);
    if (element == PE_IndicatorRadioButton) {
        painter->setPen(QPen(frame, 1));
        painter->setBrush(fill);
        painter->drawEllipse(box.adjusted(0.5, 0.5, -0.5, -0.5));
        if (option->state & State_On) {
            painter->setPen(Qt::NoPen);
            painter->setBrush(mark);
            const qreal d = side * 0.2;
            painter->drawEllipse(box.center(), d, d);
        }
        painter->restore();
        return;
    }
    const qreal radius = qBound(2, m_look.radius / 3, 5);
    drawPanel(box, painter, fill, frame, radius);
    QPen pen(mark, qMax(1.5, side / 8.0), Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin);
    painter->setPen(pen);
    painter->setBrush(Qt::NoBrush);
    if (option->state & State_NoChange) {
        painter->drawLine(QPointF(box.left() + side * 0.28, box.center().y()),
                          QPointF(box.right() - side * 0.28, box.center().y()));
    } else if (option->state & State_On) {
        QPainterPath tick;
        tick.moveTo(box.left() + side * 0.25, box.top() + side * 0.52);
        tick.lineTo(box.left() + side * 0.43, box.top() + side * 0.70);
        tick.lineTo(box.left() + side * 0.76, box.top() + side * 0.32);
        painter->drawPath(tick);
    }
    painter->restore();
}

bool Style::drawMenuItem(const QStyleOption *option, QPainter *painter, const QWidget *widget) const
{
    const auto *item = qstyleoption_cast<const QStyleOptionMenuItem *>(option);
    if (!item || item->menuItemType == QStyleOptionMenuItem::Separator
        || !(item->state & State_Selected) || !(item->state & State_Enabled))
        return false;
    const QRect r = option->rect.adjusted(2, 0, -2, 0);
    drawPanel(r, painter, option->palette.color(QPalette::Highlight), QColor(), qMin(radiusFor(r), 6));
    // The label over the highlight, in the highlight's text colour.
    QStyleOptionMenuItem label = *item;
    label.state &= ~State_Selected;
    const QColor text = option->palette.color(QPalette::HighlightedText);
    for (const auto role : {QPalette::Text, QPalette::WindowText, QPalette::ButtonText})
        label.palette.setColor(role, text);
    QProxyStyle::drawControl(CE_MenuItem, &label, painter, widget);
    return true;
}

void Style::drawPrimitive(PrimitiveElement element, const QStyleOption *option, QPainter *painter,
                          const QWidget *widget) const
{
    const QPalette &pal = option->palette;
    switch (element) {
    case PE_PanelButtonCommand: {
        const auto *b = qstyleoption_cast<const QStyleOptionButton *>(option);
        drawButtonPanel(option, painter, b && (b->features & QStyleOptionButton::Flat));
        return;
    }
    case PE_PanelButtonTool:
    case PE_PanelButtonBevel:
        drawButtonPanel(option, painter, false);
        return;
    case PE_FrameButtonTool:
    case PE_FrameButtonBevel:
    case PE_FrameDefaultButton:
        return;
    case PE_FrameLineEdit:
        drawFieldFrame(option, painter);
        return;
    case PE_PanelLineEdit:
        if (const auto *f = qstyleoption_cast<const QStyleOptionFrame *>(option); f && f->lineWidth > 0) {
            drawFieldFrame(option, painter);
            return;
        }
        break;
    case PE_FrameFocusRect:
        drawPanel(option->rect, painter, QColor(), pal.color(QPalette::Highlight), qMin(radiusFor(option->rect), 4));
        return;
    case PE_IndicatorCheckBox:
    case PE_IndicatorRadioButton:
        drawIndicator(element, option, painter);
        return;
    case PE_PanelMenu:
    case PE_FrameMenu: {
        const bool round = widget && widget->testAttribute(Qt::WA_TranslucentBackground);
        const QColor fill = element == PE_PanelMenu ? pal.color(QPalette::Base) : QColor();
        const QColor frame = element == PE_FrameMenu ? pal.color(QPalette::Mid) : QColor();
        if (round) {
            drawPanel(option->rect, painter, fill, frame, qMin(radiusFor(option->rect), 10));
        } else if (fill.isValid()) {
            painter->fillRect(option->rect, fill);
        } else {
            painter->save();
            painter->setPen(frame);
            painter->drawRect(option->rect.adjusted(0, 0, -1, -1));
            painter->restore();
        }
        return;
    }
    case PE_PanelTipLabel:
        painter->fillRect(option->rect, pal.color(QPalette::ToolTipBase));
        painter->save();
        painter->setPen(pal.color(QPalette::Mid));
        painter->drawRect(option->rect.adjusted(0, 0, -1, -1));
        painter->restore();
        return;
    case PE_PanelItemViewItem: {
        const auto *v = qstyleoption_cast<const QStyleOptionViewItem *>(option);
        const bool selected = option->state & State_Selected;
        const bool hover = (option->state & State_MouseOver) && (option->state & State_Enabled);
        if (!v || (!selected && !hover))
            break;
        QStyleOptionViewItem plain = *v;
        plain.state &= ~(State_Selected | State_MouseOver);
        QProxyStyle::drawPrimitive(element, &plain, painter, widget);
        const QColor accent = pal.color(QPalette::Highlight);
        const QColor fill = selected ? accent : mix(pal.color(QPalette::Base), accent, 0.14);
        const bool alone = v->viewItemPosition == QStyleOptionViewItem::OnlyOne
            || v->viewItemPosition == QStyleOptionViewItem::Invalid;
        if (alone)
            drawPanel(option->rect, painter, fill, QColor(), qMin(radiusFor(option->rect), 6));
        else
            painter->fillRect(option->rect, fill);
        return;
    }
    case PE_FrameGroupBox:
    case PE_FrameTabWidget:
        drawPanel(option->rect, painter, element == PE_FrameTabWidget ? pal.color(QPalette::Window) : QColor(),
                  pal.color(QPalette::Mid), radiusFor(option->rect));
        return;
    default:
        break;
    }
    QProxyStyle::drawPrimitive(element, option, painter, widget);
}

} // namespace uqstyle
