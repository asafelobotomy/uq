// Tests for uqhandoff.cpp: the same cases as tests/handoff.rs.
#include "uqhandoff.h"

#include <QTest>

using namespace uqhandoff;

class TstUqHandoff : public QObject {
    Q_OBJECT
private slots:
    void clean()
    {
        const QByteArray out = "{\"event\":\"progress\",\"percent\":50}\n"
                               "{\"event\":\"result\",\"clean\":true,\"findings\":[],\"pack_errors\":[]}\n";
        QCOMPARE(readScan(0, out, {}).kind, ScanAnswer::Clean);
        QCOMPARE(readScan(2, out, {}).kind, ScanAnswer::Failed);
    }
    void threats()
    {
        const QByteArray out = R"({"event":"result","clean":false,"findings":[{"path":"/a","threat_name":"Eicar"},{"path":"/b","threat_name":"Eicar"},{"path":"/c"}]})";
        const ScanAnswer a = readScan(1, out, {});
        QCOMPARE(a.kind, ScanAnswer::Threats);
        QCOMPARE(a.threatNames(), QStringLiteral("Eicar, unknown threat"));
        QCOMPARE(a.findings.first().path, QStringLiteral("/a"));
    }
    void busyAndFailures()
    {
        QCOMPARE(readScan(3, {}, {}).kind, ScanAnswer::Busy);
        const QByteArray pack = R"({"event":"result","clean":false,"findings":[],"pack_errors":[{"error":"freshclam failed"}]})";
        QCOMPARE(readScan(4, pack, {}).reason, QStringLiteral("freshclam failed"));
        QCOMPARE(readScan(2, {}, "\n  boom \n").reason, QStringLiteral("boom"));
        QCOMPARE(readScan(-1, {}, {}).reason, QStringLiteral("oysterAV gave no result"));
        QVERIFY(oystMissing().contains(QLatin1String(kOystPackage)));
        QVERIFY(readScan(5, {}, {}).reason.contains(QLatin1String("ClamAV")));
        QCOMPARE(readScan(2, pack, "no database\n").reason, QStringLiteral("no database"));
        const QByteArray half = R"({"event":"result","clean":true,"findings":[],"pack_errors":[{"error":"yara skipped"}]})";
        QCOMPARE(readScan(0, half, {}).reason, QStringLiteral("yara skipped"));
        QCOMPARE(readScan(1, R"({"event":"result","clean":false,"findings":[]})", {}).threatNames(),
                 QStringLiteral("unknown threat"));
    }
    void percent()
    {
        QCOMPARE(scanPercent(R"({"event":"progress","percent":140})"), 100.0);
        QCOMPARE(scanPercent(R"({"event":"result"})"), -1.0);
    }
    void fetch()
    {
        QCOMPARE(fetchArgs("https://x/y.zip", "/tmp/y.zip", "uqbit", "ab"),
                 QStringList({"fetch", "https://x/y.zip", "--to", "/tmp/y.zip", "--from", "uqbit", "--json",
                              "--checksum", "sha256:ab"}));
        const FetchEvent p = readFetchLine(R"({"event":"progress","received":5,"size":10})");
        QCOMPARE(p.kind, FetchEvent::Progress);
        QCOMPARE(p.received, 5);
        QCOMPARE(p.size, 10);
        QCOMPARE(readFetchLine(R"({"event":"failed","error":"404"})").error, QStringLiteral("404"));
        QCOMPARE(readFetchLine("junk").kind, FetchEvent::Other);
        QCOMPARE(fetchOutcome(0), FetchOutcome::Done);
        QCOMPARE(fetchOutcome(1), FetchOutcome::Failed);
        QCOMPARE(fetchOutcome(2), FetchOutcome::NotTaken);
        QCOMPARE(fetchOutcome(3), FetchOutcome::Cancelled);
        QCOMPARE(fetchOutcome(-1), FetchOutcome::NotTaken);
    }
};

QTEST_GUILESS_MAIN(TstUqHandoff)
#include "tst_uqhandoff.moc"
