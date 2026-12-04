// uq-wheel: with guardWidgets() installed, the wheel over a value widget scrolls the scroll area.
#include "../uqwheel.h"

#include <QApplication>
#include <QComboBox>
#include <QScrollArea>
#include <QScrollBar>
#include <QSlider>
#include <QSpinBox>
#include <QTabBar>
#include <QTest>
#include <QVBoxLayout>
#include <QWheelEvent>
#include <QtTest/qtestspontaneevent.h>

class TstUqWheelWidgets : public QObject
{
    Q_OBJECT

    QScrollArea *area = nullptr;
    QComboBox *combo = nullptr;
    QSpinBox *spin = nullptr;
    QSlider *slider = nullptr;
    QSlider *kept = nullptr;
    QTabBar *tabs = nullptr;

    void build()
    {
        delete area;
        area = new QScrollArea;
        auto *page = new QWidget;
        auto *col = new QVBoxLayout(page);
        tabs = new QTabBar;
        tabs->addTab(QStringLiteral("One"));
        tabs->addTab(QStringLiteral("Two"));
        combo = new QComboBox;
        combo->addItems({QStringLiteral("a"), QStringLiteral("b"), QStringLiteral("c")});
        combo->setCurrentIndex(1);
        spin = new QSpinBox;
        spin->setValue(50);
        slider = new QSlider(Qt::Horizontal);
        slider->setValue(50);
        kept = new QSlider(Qt::Horizontal);
        kept->setValue(50);
        kept->setProperty("uqWheelChanges", true);
        for (QWidget *w : {static_cast<QWidget *>(tabs), static_cast<QWidget *>(combo), static_cast<QWidget *>(spin),
                           static_cast<QWidget *>(slider), static_cast<QWidget *>(kept)})
            col->addWidget(w);
        col->addSpacing(2000);
        area->setWidget(page);
        area->resize(300, 200);
        area->show();
        QVERIFY(QTest::qWaitForWindowExposed(area));
    }

    void wheelOver(QWidget *w)
    {
        const QPointF pos(w->width() / 2.0, w->height() / 2.0);
        QWheelEvent ev(pos, w->mapToGlobal(pos), QPoint(), QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                       Qt::NoScrollPhase, false);
        // As from the mouse: only a spontaneous wheel event is offered to the parents in turn.
        QSpontaneKeyEvent::setSpontaneous(&ev);
        qApp->notify(w, &ev);
    }

    int scrolled() const { return area->verticalScrollBar()->value(); }

private slots:
    void unguarded()
    {
        build();
        wheelOver(combo);
        QVERIFY(combo->currentIndex() != 1);
        wheelOver(spin);
        QVERIFY(spin->value() != 50);
        wheelOver(slider);
        QVERIFY(slider->value() != 50);
        wheelOver(tabs);
        QCOMPARE(tabs->currentIndex(), 1);
        QCOMPARE(scrolled(), 0);
    }

    void guarded()
    {
        uqwheel::guardWidgets();
        uqwheel_guard_widgets(); // the C name; a second call is harmless
        build();
        int last = 0;
        for (QWidget *w : {static_cast<QWidget *>(tabs), static_cast<QWidget *>(combo), static_cast<QWidget *>(spin),
                           static_cast<QWidget *>(slider)}) {
            wheelOver(w);
            QVERIFY2(scrolled() > last, w->metaObject()->className());
            last = scrolled();
        }
        QCOMPARE(tabs->currentIndex(), 0);
        QCOMPARE(combo->currentIndex(), 1);
        QCOMPARE(spin->value(), 50);
        QCOMPARE(slider->value(), 50);
    }

    void optOutKeepsTheWheel()
    {
        build();
        wheelOver(kept);
        QVERIFY(kept->value() != 50);
        QCOMPARE(scrolled(), 0);
    }

    void scrollBarsStillWork()
    {
        build();
        wheelOver(area->verticalScrollBar());
        QVERIFY(scrolled() > 0);
    }

    void cleanupTestCase() { delete area; }
};

QTEST_MAIN(TstUqWheelWidgets)
#include "tst_uqwheel_widgets.moc"
