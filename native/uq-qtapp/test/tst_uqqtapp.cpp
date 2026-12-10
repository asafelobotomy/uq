// uq-qtapp's tests: settings (every key type, a bad file, ..) and mimeapps.list (lookup order,
// what a write keeps).
#include "uqmimeapps.h"
#include "uqsettings.h"

#include <QDir>
#include <QFile>
#include <QJsonArray>
#include <QTemporaryDir>
#include <QTest>

static void write(const QString &path, const QByteArray &data)
{
    QFile f(path);
    QVERIFY(f.open(QIODevice::WriteOnly));
    f.write(data);
}

static QByteArray read(const QString &path)
{
    QFile f(path);
    return f.open(QIODevice::ReadOnly) ? f.readAll() : QByteArray();
}

static const QList<uqsettings::Key> &keys()
{
    static const QList<uqsettings::Key> all = {
        {"wrap", "bool", true, {}, {}, "Wrap lines."},
        {"view", "choice", QStringLiteral("list"), {"list", "grid"}, {}, "How files show."},
        {"folder", "text", QStringLiteral("~/Downloads"), {}, QStringLiteral("^~?/[^\\x00-\\x1f]{0,200}$"), "Where."},
        {"limit", "int", 5, {}, {}, "How many.", 1, 99},
    };
    return all;
}

class TstUqQtApp : public QObject {
    Q_OBJECT
private slots:
    void settings()
    {
        QTemporaryDir dir;
        const QString path = dir.filePath("app/config.json");
        uqsettings::Settings s(keys(), path);
        QCOMPARE(s.boolean("wrap"), true);
        QCOMPARE(s.text("view"), QString("list"));
        QCOMPARE(s.number("limit"), 5);
        QVERIFY(!s.value("nope").isValid());
        QVERIFY(s.set("wrap", "off").isEmpty());
        QVERIFY(s.set("view", "grid").isEmpty());
        QVERIFY(!s.set("view", "tiles").isEmpty());
        QVERIFY(s.set("limit", "42").isEmpty());
        QVERIFY(!s.set("limit", "100").isEmpty());
        QVERIFY(!s.set("limit", "-1").isEmpty());
        QVERIFY(!s.set("limit", "4x").isEmpty());
        QVERIFY(s.set("folder", "~/Videos").isEmpty());
        QVERIFY(!s.set("folder", "relative").isEmpty());
        QVERIFY(!s.set("folder", "~/a/../../etc").isEmpty());
        QVERIFY(!s.set("nope", "1").isEmpty());
        uqsettings::Settings again(keys(), path);
        QCOMPARE(again.boolean("wrap"), false);
        QCOMPARE(again.text("view"), QString("grid"));
        QCOMPARE(again.number("limit"), 42);
        QCOMPARE(again.text("folder"), QString("~/Videos"));
        QVERIFY(again.reset("view").isEmpty());
        QCOMPARE(uqsettings::Settings(keys(), path).text("view"), QString("list"));

        const QJsonArray list = again.describe().value("settings").toArray();
        QCOMPARE(list.size(), 4);
        QCOMPARE(list.at(3).toObject().value("max").toInt(), 99);
        QCOMPARE(list.at(1).toObject().value("choices").toArray().size(), 2);
        QVERIFY(!list.at(0).toObject().contains("min"));
    }

    void badFile()
    {
        QTemporaryDir dir;
        const QString path = dir.filePath("config.json");
        // Bad values and unknown keys fall back; a number in the file reads as an int.
        write(path, R"({"wrap": "maybe", "view": "grid", "limit": 7, "other": 1, "folder": 3})");
        uqsettings::Settings s(keys(), path);
        QCOMPARE(s.boolean("wrap"), true);
        QCOMPARE(s.text("view"), QString("grid"));
        QCOMPARE(s.number("limit"), 7);
        QCOMPARE(s.text("folder"), QString("~/Downloads"));
        write(path, "not json");
        s.load();
        QCOMPARE(s.text("view"), QString("list"));
    }

    void paths()
    {
        qputenv("UQQTAPP_TEST_CONFIG", "/tmp/x.json");
        QCOMPARE(uqsettings::configPath("UQQTAPP_TEST_CONFIG", "app"), QString("/tmp/x.json"));
        qunsetenv("UQQTAPP_TEST_CONFIG");
        qputenv("XDG_CONFIG_HOME", "/cfg");
        QCOMPARE(uqsettings::configPath("UQQTAPP_TEST_CONFIG", "app"), QString("/cfg/app/config.json"));
        qputenv("XDG_CONFIG_HOME", "relative");
        QVERIFY(uqsettings::configPath("UQQTAPP_TEST_CONFIG", "app").endsWith("/.config/app/config.json"));
        QVERIFY(uqmimeapps::userPath().endsWith("/.config/mimeapps.list"));
        qunsetenv("XDG_CONFIG_HOME");
        QCOMPARE(uqsettings::expandHome("~/a"), QDir::homePath() + "/a");
        QCOMPARE(uqsettings::expandHome("/a/~"), QString("/a/~"));
        QVERIFY(uqmimeapps::systemPaths().last().startsWith("/usr/share/applications/"));
    }

    void mimeapps()
    {
        QTemporaryDir dir;
        const QString user = dir.filePath("u/mimeapps.list");
        const QString sys = dir.filePath("sys.list");
        write(sys, "[Default Applications]\nvideo/mp4=vlc.desktop;mpv.desktop;\naudio/mpeg=vlc.desktop;\n");
        QCOMPARE(uqmimeapps::defaultFor("video/mp4", user, {sys}), QString("vlc.desktop"));
        const QStringList types{"video/mp4", "audio/mpeg"};
        QJsonObject st = uqmimeapps::status(types, "reelo.desktop", {{"video", "video/mp4"}}, user, {sys});
        QCOMPARE(st.value("ours").toInt(), 0);
        QCOMPARE(st.value("default").toBool(), false);
        QCOMPARE(st.value("others").toObject().value("vlc.desktop").toInt(), 2);
        QCOMPARE(st.value("video").toString(), QString("vlc.desktop"));
        QVERIFY(uqmimeapps::makeDefault(types, "reelo.desktop", user).isEmpty());
        st = uqmimeapps::status(types, "reelo.desktop", {}, user, {sys});
        QCOMPARE(st.value("ours").toInt(), 2);
        QVERIFY(st.value("default").toBool());
        QCOMPARE(read(sys).count("vlc"), 2); // the system's file is never touched
    }

    void withDefaults()
    {
        const QString in = "[Added Associations]\nvideo/mp4=a.desktop;\n\n[Default Applications]\n"
                           "video/mp4=vlc.desktop;\nimage/png=uqview.desktop;\n\n[Removed Associations]\n";
        const QString out = uqmimeapps::withDefaults(in, {"video/mp4", "audio/mpeg"}, "r.desktop");
        QCOMPARE(out, QString("[Added Associations]\nvideo/mp4=a.desktop;\n\n[Default Applications]\n"
                              "video/mp4=r.desktop;\nimage/png=uqview.desktop;\naudio/mpeg=r.desktop;\n\n"
                              "[Removed Associations]\n"));
        QCOMPARE(uqmimeapps::withDefaults("", {"a/b"}, "r.desktop"),
                 QString("[Default Applications]\na/b=r.desktop;\n"));
    }
};

QTEST_GUILESS_MAIN(TstUqQtApp)
#include "tst_uqqtapp.moc"
