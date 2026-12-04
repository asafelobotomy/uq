// uq-wheel: with guardQuick() installed, the wheel over a value control scrolls the page instead.
#include "../uqwheel.h"

#include <QQuickItem>
#include <QQuickStyle>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QTest>
#include <QWheelEvent>

class TstUqWheelQuick : public QObject
{
    Q_OBJECT

    QQmlApplicationEngine *engine = nullptr;
    QQuickWindow *view = nullptr;
    QObject *root = nullptr;

    QQuickItem *item(const char *name) const { return root->property(name).value<QQuickItem *>(); }
    qreal pageY() const { return item("page")->property("contentY").toReal(); }

    // One notch down the page with the pointer over the middle of `target`.
    void wheelOver(QQuickItem *target, int notches = 1)
    {
        const QPointF pos = target->mapToScene(QPointF(target->width() / 2, target->height() / 2));
        for (int i = 0; i < notches; i++) {
            QWheelEvent ev(pos, view->mapToGlobal(pos), QPoint(), QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                           Qt::NoScrollPhase, false);
            QCoreApplication::sendEvent(view, &ev);
        }
        QCoreApplication::processEvents();
    }

    void load()
    {
        delete engine;
        engine = new QQmlApplicationEngine;
        engine->load(QUrl::fromLocalFile(QStringLiteral(PAGE_QML)));
        QCOMPARE(engine->rootObjects().size(), 1);
        root = engine->rootObjects().constFirst();
        view = qobject_cast<QQuickWindow *>(root);
        QVERIFY(view);
        QVERIFY(QTest::qWaitForWindowExposed(view));
    }

private slots:
    void initTestCase() { QQuickStyle::setStyle(QStringLiteral("Basic")); }

    // The fault this kit fixes, so the page really is one where the wheel changes values.
    void unguarded()
    {
        load();
        wheelOver(item("combo"));
        QVERIFY(item("combo")->property("currentIndex").toInt() != 1);
        wheelOver(item("spin"));
        QVERIFY(item("spin")->property("value").toInt() != 50);
        wheelOver(item("slider"));
        QVERIFY(item("slider")->property("value").toReal() != 5.0);
        wheelOver(item("tabs"));
        QCOMPARE(item("tabs")->property("currentIndex").toInt(), 1);
        QCOMPARE(pageY(), 0.0);
    }

    void guarded_data()
    {
        QTest::addColumn<QByteArray>("control");
        QTest::addColumn<QByteArray>("property");
        QTest::newRow("combo box") << QByteArray("combo") << QByteArray("currentIndex");
        QTest::newRow("slider") << QByteArray("slider") << QByteArray("value");
        QTest::newRow("spin box") << QByteArray("spin") << QByteArray("value");
        QTest::newRow("tab bar") << QByteArray("tabs") << QByteArray("currentIndex");
    }

    void guarded()
    {
        QFETCH(QByteArray, control);
        QFETCH(QByteArray, property);
        uqwheel::guardQuick();
        uqwheel_guard_quick(); // the C name; a second call is harmless
        load();
        const QVariant before = item(control)->property(property);
        wheelOver(item(control), 2);
        QCOMPARE(item(control)->property(property), before);
        QTRY_VERIFY(pageY() > 0.0);
    }

    void innerViewScrollsFirst()
    {
        load();
        QQuickItem *spin = root->findChild<QQuickItem *>(QStringLiteral("innerSpin"));
        QVERIFY(spin);
        wheelOver(spin);
        QCOMPARE(spin->property("value").toInt(), 7);
        QTRY_VERIFY(item("inner")->property("contentY").toReal() > 0.0);
        QCOMPARE(pageY(), 0.0);
    }

    void noViewNothingHappens()
    {
        load();
        wheelOver(item("loose"), 2);
        QCOMPARE(item("loose")->property("value").toInt(), 3);
        QCOMPARE(pageY(), 0.0);
    }

    void optOutKeepsTheWheel()
    {
        load();
        wheelOver(item("kept"));
        QVERIFY(item("kept")->property("value").toReal() != 5.0);
        QCOMPARE(pageY(), 0.0);
    }

    void aViewOnTopKeepsTheWheel()
    {
        load();
        wheelOver(item("above"));
        QTRY_VERIFY(item("above")->property("contentY").toReal() > 0.0);
        QCOMPARE(item("under")->property("value").toInt(), 9);
        QCOMPARE(pageY(), 0.0);
    }

    void besideAControlStillScrolls()
    {
        load();
        const QPointF pos(380, 200);
        QWheelEvent ev(pos, view->mapToGlobal(pos), QPoint(), QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                       Qt::NoScrollPhase, false);
        QCoreApplication::sendEvent(view, &ev);
        QTRY_VERIFY(pageY() > 0.0);
    }

    void cleanupTestCase() { delete engine; }
};

QTEST_MAIN(TstUqWheelQuick)
#include "tst_uqwheel_quick.moc"
