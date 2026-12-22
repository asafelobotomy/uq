// What uQ's Qt style draws: accent default buttons, rounded corners, readable outlines, checked
// boxes, scroll bars without arrows.
#include "fixture.h"
#include "uqstyle.h"

#include <QApplication>
#include <QCheckBox>
#include <QLineEdit>
#include <QPushButton>
#include <QJsonDocument>
#include <QJsonObject>
#include <QScrollBar>
#include <QTemporaryFile>
#include <QStyleOptionSlider>
#include <QTest>
#include <QVBoxLayout>

using uqstyle::Style;

namespace {

bool near(const QColor &a, const QColor &b)
{
    return qAbs(a.red() - b.red()) <= 3 && qAbs(a.green() - b.green()) <= 3 && qAbs(a.blue() - b.blue()) <= 3;
}

// `w` drawn on a window-coloured page, the way it shows in a dialog.
QImage shot(QWidget *w, const QSize &size)
{
    QWidget page;
    page.setAutoFillBackground(true);
    auto *layout = new QVBoxLayout(&page);
    layout->setContentsMargins(0, 0, 0, 0);
    w->setParent(&page);
    w->setFixedSize(size);
    layout->addWidget(w);
    page.resize(size);
    page.show();
    QApplication::processEvents();
    // The offscreen pointer rests at 0,0, over the widget: draw it as it looks without the mouse.
    w->setAttribute(Qt::WA_UnderMouse, false);
    const QImage img = page.grab().toImage().convertToFormat(QImage::Format_RGB32);
    w->setParent(nullptr);
    return img;
}

} // namespace

class TstUqStyleRender : public QObject {
    Q_OBJECT

    QTemporaryDir m_dir;
    Style *m_style = nullptr;
    QPalette m_pal;

    void useTokens(QByteArray json)
    {
        QVERIFY(writeTokens(m_dir, json));
        m_style = new Style(m_dir.filePath(QStringLiteral("tokens.json")));
        QApplication::setStyle(m_style);
        m_pal = QApplication::palette();
    }

private slots:
    void init() { useTokens(read(golden(QStringLiteral("gruvbox-dark")))); }

    void defaultButtonIsTheAccentWithRoundCorners()
    {
        auto *b = new QPushButton(QStringLiteral("OK"));
        b->setDefault(true);
        const QImage img = shot(b, QSize(120, 32));
        QVERIFY(near(img.pixelColor(8, 16), m_pal.color(QPalette::Highlight)));
        QVERIFY(near(img.pixelColor(0, 0), m_pal.color(QPalette::Window)));
        delete b;
    }

    void squareCornersWhenTheRadiusIsZero()
    {
        QByteArray json = read(golden(QStringLiteral("gruvbox-dark")));
        json.replace("\"radius\": 10", "\"radius\": 0");
        useTokens(json);
        auto *b = new QPushButton(QStringLiteral("OK"));
        b->setDefault(true);
        const QImage img = shot(b, QSize(120, 32));
        QVERIFY(near(img.pixelColor(0, 0), m_pal.color(QPalette::Highlight)));
        delete b;
    }

    void textFieldOutlineStandsOut()
    {
        auto *e = new QLineEdit;
        const QImage img = shot(e, QSize(160, 30));
        const QColor top = img.pixelColor(80, 0);
        QVERIFY2(uqstyle::contrast(top, m_pal.color(QPalette::Window)) >= 3.0,
                 qPrintable(top.name() + QStringLiteral(" on ") + m_pal.color(QPalette::Window).name()));
        QVERIFY(near(img.pixelColor(80, 15), m_pal.color(QPalette::Base)));
        delete e;
    }

    void controlsHaveRoomAroundTheirText()
    {
        QLineEdit e(QStringLiteral("Downloads"));
        QPushButton b(QStringLiteral("&OK"));
        QVERIFY(e.sizeHint().height() >= 30);
        QVERIFY(b.sizeHint().height() >= 30);
        QStyleOptionFrame opt;
        opt.initFrom(&e);
        opt.rect = QRect(0, 0, 160, 30);
        opt.lineWidth = 1;
        QVERIFY(m_style->subElementRect(QStyle::SE_LineEditContents, &opt, &e).left() >= 4);
        QCOMPARE(m_style->styleHint(QStyle::SH_UnderlineShortcut), 0);
        QCOMPARE(m_style->look().radius, 10);
    }

    void checkedBoxIsTheAccentWithATick()
    {
        auto *c = new QCheckBox;
        c->setChecked(true);
        const QImage img = shot(c, QSize(24, 24));
        int accent = 0, tick = 0;
        for (int y = 0; y < img.height(); ++y) {
            for (int x = 0; x < img.width(); ++x) {
                accent += near(img.pixelColor(x, y), m_pal.color(QPalette::Highlight));
                tick += near(img.pixelColor(x, y), m_pal.color(QPalette::HighlightedText));
            }
        }
        QVERIFY2(accent > 100, qPrintable(QString::number(accent)));
        QVERIFY2(tick > 5, qPrintable(QString::number(tick)));
        delete c;
    }

    void scrollBarsHaveNoArrows()
    {
        QScrollBar bar(Qt::Vertical);
        bar.setRange(0, 100);
        bar.setPageStep(25);
        bar.resize(12, 200);
        QStyleOptionSlider opt;
        opt.initFrom(&bar);
        opt.orientation = Qt::Vertical;
        opt.minimum = 0;
        opt.maximum = 100;
        opt.pageStep = 25;
        opt.sliderPosition = 100;
        opt.rect = QRect(0, 0, 12, 200);
        QVERIFY(m_style->subControlRect(QStyle::CC_ScrollBar, &opt, QStyle::SC_ScrollBarAddLine).isEmpty());
        const QRect handle = m_style->subControlRect(QStyle::CC_ScrollBar, &opt, QStyle::SC_ScrollBarSlider);
        QCOMPARE(handle.height(), 40);
        QCOMPARE(handle.bottom(), 199);
        QCOMPARE(m_style->hitTestComplexControl(QStyle::CC_ScrollBar, &opt, QPoint(6, 10)),
                 QStyle::SC_ScrollBarSubPage);
    }

    // Thin and there without a scroll; wider, or gone until it moves, when the tokens say so.
    void scrollBarsStayUnlessTheTokensSayHide()
    {
        const auto styled = [](int size, bool hide) {
            QJsonObject t = QJsonDocument::fromJson(read(golden(QStringLiteral("graphite-dark")))).object();
            t["scrollbar"] = QJsonObject{{"size", size}, {"auto_hide", hide}};
            QTemporaryFile f;
            [[maybe_unused]] const bool open = f.open();
            f.write(QJsonDocument(t).toJson());
            f.flush();
            return std::make_unique<uqstyle::Style>(f.fileName());
        };
        const auto handle = [](QScrollBar &bar) {
            const QImage img = bar.grab().toImage();
            const QColor empty = img.pixelColor(0, 0);
            int n = 0;
            for (int x = 0; x < img.width(); ++x)
                n += img.pixelColor(x, 20) != empty;
            return n;
        };
        for (const auto &[size, hide] : {std::pair{4, false}, {11, false}, {4, true}}) {
            const auto style = styled(size, hide);
            QCOMPARE(style->pixelMetric(QStyle::PM_ScrollBarExtent), size + 4);
            QScrollBar bar(Qt::Vertical);
            bar.setStyle(style.get());
            bar.setRange(0, 100);
            bar.setPageStep(100);
            bar.resize(size + 4, 200);
            QCOMPARE(handle(bar), hide ? 0 : size);
            bar.setValue(1);
            QCOMPARE(handle(bar), size);
            if (hide)
                QTRY_COMPARE_WITH_TIMEOUT(handle(bar), 0, 3000);
        }
    }
};

QTEST_MAIN(TstUqStyleRender)
#include "tst_uqstyle_render.moc"
