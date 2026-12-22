// The palette, contrast, plugin and live-follow behaviour of uQ's Qt style.
#include "fixture.h"
#include "uqstyle.h"
#include "uqtheme.h"

#include <QApplication>
#include <QPushButton>
#include <QSignalSpy>
#include <QStyleFactory>
#include <QPainter>
#include <QStyleOptionSlider>
#include <QTest>


using uqstyle::Style;

// Stands in for the item qqc2-desktop-style draws a Qt Quick scroll bar with.
class QuickBar : public QObject {
    Q_OBJECT
public:
    int sized = 0, painted = 0;
public slots:
    void updateSizeHint() { ++sized; }
    void updateItem() { ++painted; }
};

class TstUqStyle : public QObject {
    Q_OBJECT

private slots:
    void paletteIsTheTokens()
    {
        const QVariantMap t = uqtheme::load(golden(QStringLiteral("gruvbox-dark")));
        const QVariantMap c = t.value(QStringLiteral("colors")).toMap();
        const auto hex = [&c](const char *k) { return QColor(c.value(QLatin1String(k)).toString()); };
        const QPalette p = Style(golden(QStringLiteral("gruvbox-dark"))).standardPalette();
        QCOMPARE(p.color(QPalette::Window), hex("bg"));
        QCOMPARE(p.color(QPalette::WindowText), hex("text"));
        QCOMPARE(p.color(QPalette::Base), hex("surface"));
        QCOMPARE(p.color(QPalette::Button), hex("surface_alt"));
        QCOMPARE(p.color(QPalette::Highlight), hex("accent"));
        QCOMPARE(p.color(QPalette::HighlightedText), hex("accent_text"));
        QCOMPARE(p.color(QPalette::Mid), hex("border"));
        QCOMPARE(p.color(QPalette::PlaceholderText), hex("text_muted"));
        QCOMPARE(p.color(QPalette::Disabled, QPalette::Text), hex("text_muted"));
        QCOMPARE(p.color(QPalette::Inactive, QPalette::Highlight), hex("accent"));
    }

    void withoutUqItIsFusion()
    {
        Style s(QStringLiteral("/nonexistent/uq/theme/tokens.json"));
        QVERIFY(!s.look().present);
        std::unique_ptr<QStyle> fusion(QStyleFactory::create(QStringLiteral("Fusion")));
        QCOMPARE(s.standardPalette(), fusion->standardPalette());
        QPalette p = fusion->standardPalette();
        s.polish(p);
        QCOMPARE(p, fusion->standardPalette());
    }

    void everyThemeIsReadable_data()
    {
        QTest::addColumn<QString>("variant");
        for (const QString &v : goldenVariants())
            QTest::newRow(qPrintable(v)) << v;
    }

    // WCAG: 4.5:1 for text, 3:1 for what marks out a control (its outline, a checked box).
    void everyThemeIsReadable()
    {
        QFETCH(QString, variant);
        const QPalette p = Style(golden(variant)).standardPalette();
        const auto ratio = [&p](QPalette::ColorRole fg, QPalette::ColorRole bg) {
            return uqstyle::contrast(p.color(fg), p.color(bg));
        };
        const struct {
            QPalette::ColorRole fg, bg;
        } text[] = {{QPalette::WindowText, QPalette::Window},       {QPalette::Text, QPalette::Base},
                    {QPalette::ButtonText, QPalette::Button},       {QPalette::HighlightedText, QPalette::Highlight},
                    {QPalette::ToolTipText, QPalette::ToolTipBase}, {QPalette::PlaceholderText, QPalette::Base}};
        for (const auto &pair : text) {
            const qreal r = ratio(pair.fg, pair.bg);
            QVERIFY2(r >= 4.5, qPrintable(QStringLiteral("roles %1 on %2: %3:1").arg(pair.fg).arg(pair.bg).arg(r)));
        }
        const QColor frame = uqstyle::controlFrame(p);
        QVERIFY(uqstyle::contrast(frame, p.color(QPalette::Window)) >= 3.0);
        QVERIFY(uqstyle::contrast(frame, p.color(QPalette::Base)) >= 3.0);
        QVERIFY(ratio(QPalette::Highlight, QPalette::Window) >= 3.0);
    }

    void pluginLoadsByName()
    {
        QCoreApplication::addLibraryPath(QStringLiteral(UQ_PLUGIN_DIR));
        QVERIFY(QStyleFactory::keys().contains(QStringLiteral("uq"), Qt::CaseInsensitive));
        std::unique_ptr<QStyle> s(QStyleFactory::create(QStringLiteral("uq")));
        QVERIFY(s);
        QCOMPARE(s->name(), QStringLiteral("uq"));
        QCOMPARE(s->metaObject()->className(), "uqstyle::Style");
    }

    void followsAThemeChangeLive()
    {
        QTemporaryDir dir;
        QVERIFY(writeTokens(dir, read(golden(QStringLiteral("gruvbox-dark")))));
        auto *style = new Style(dir.filePath(QStringLiteral("tokens.json")));
        QApplication::setStyle(style);
        QPushButton button(QStringLiteral("OK"));
        button.show();
        int restyled = 0;
        struct Counter : QObject {
            int *n;
            explicit Counter(int *n) : n(n) {}
            bool eventFilter(QObject *, QEvent *e) override
            {
                *n += e->type() == QEvent::StyleChange;
                return false;
            }
        } counter(&restyled);
        button.installEventFilter(&counter);
        QSignalSpy changed(style, &Style::lookChanged);

        QByteArray next = read(golden(QStringLiteral("dracula-dark")));
        next.replace("\"radius\": 10", "\"radius\": 3");
        QVERIFY(next.contains("\"radius\": 3"));
        QVERIFY(writeTokens(dir, next));
        QTRY_VERIFY_WITH_TIMEOUT(changed.count() >= 1, 5000);
        const QVariantMap c = uqtheme::parse(next).value(QStringLiteral("colors")).toMap();
        QCOMPARE(qApp->palette().color(QPalette::Highlight), QColor(c.value(QStringLiteral("accent")).toString()));
        QCOMPARE(qApp->palette().color(QPalette::Window), QColor(c.value(QStringLiteral("bg")).toString()));
        QCOMPARE(style->look().radius, 3);
        QVERIFY(restyled > 0);
    }

    // No widget event reaches a Qt Quick bar: it is asked to measure and draw itself again.
    void quickScrollBarsFollowTheirSettingsLive()
    {
        const QByteArray thin = read(golden(QStringLiteral("graphite-dark")));
        QByteArray wide = thin;
        QVERIFY(wide.contains("\"size\": 4"));
        wide.replace("\"size\": 4", "\"size\": 11");
        QTemporaryDir dir;
        QVERIFY(writeTokens(dir, thin));
        auto *style = new Style(dir.filePath(QStringLiteral("tokens.json")));
        QApplication::setStyle(style);
        QuickBar bar;
        QStyleOptionSlider opt;
        opt.styleObject = &bar;
        opt.rect = QRect(0, 0, 8, 100);
        QImage img(8, 100, QImage::Format_ARGB32_Premultiplied);
        QPainter painter(&img);
        style->drawComplexControl(QStyle::CC_ScrollBar, &opt, &painter);
        QVERIFY(writeTokens(dir, wide));
        QTRY_COMPARE_WITH_TIMEOUT(bar.sized, 1, 5000);
        QCOMPARE(bar.painted, 1);
        QCOMPARE(style->pixelMetric(QStyle::PM_ScrollBarExtent), 15);
    }
};

QTEST_MAIN(TstUqStyle)
#include "tst_uqstyle.moc"
