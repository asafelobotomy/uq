// uq-handoff 1.0.0
// The contract with oysterAV and hauler (uqhandoff.h).
#include "uqhandoff.h"

#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStandardPaths>

namespace uqhandoff {

QString oystMissing()
{
    return QStringLiteral("oysterAV isn't installed (oyst-cli not found; package: oysterav)");
}

QString oystCli(const char *envVar)
{
    const QString env = qEnvironmentVariable(envVar);
    if (!env.isEmpty())
        return env;
    return QStandardPaths::findExecutable(QStringLiteral("oyst-cli"));
}

QString ScanAnswer::threatNames() const
{
    QStringList names;
    for (const Finding &f : findings)
        if (!names.contains(f.threat))
            names << f.threat;
    return names.join(QStringLiteral(", "));
}

namespace {
QString clip(const QString &s) { return s.trimmed().left(300); }
ScanAnswer failed(const QString &why)
{
    ScanAnswer a;
    a.reason = clip(why);
    return a;
}
} // namespace

ScanAnswer readScan(int exitCode, const QByteArray &out, const QByteArray &err)
{
    ScanAnswer a;
    if (exitCode == kOystBusy) {
        a.kind = ScanAnswer::Busy;
        return a;
    }
    QString firstErr;
    for (const QByteArray &line : err.split('\n'))
        if (!line.trimmed().isEmpty()) {
            firstErr = QString::fromUtf8(line);
            break;
        }
    if (exitCode == kOystNoPack)
        return failed(firstErr.isEmpty() ? QStringLiteral("oysterAV has no ClamAV yet (its required pack is missing)") : firstErr);
    QJsonObject result;
    bool found = false;
    for (const QByteArray &line : out.split('\n')) {
        const QJsonObject o = QJsonDocument::fromJson(line.trimmed()).object();
        if (o.value(QLatin1String("event")).toString() == QLatin1String("result")) {
            result = o; // the last one counts
            found = true;
        }
    }
    for (const QJsonValue &v : result.value(QLatin1String("findings")).toArray()) {
        const QJsonObject f = v.toObject();
        a.findings.append({f.value(QLatin1String("path")).toString(),
                           f.value(QLatin1String("threat_name")).toString(QStringLiteral("unknown threat"))});
    }
    if (exitCode == kOystThreats && a.findings.isEmpty())
        a.findings.append({QString(), QStringLiteral("unknown threat")});
    if (!a.findings.isEmpty()) {
        a.kind = ScanAnswer::Threats;
        return a;
    }
    const QJsonArray problems = result.value(QLatin1String("pack_errors")).toArray();
    const QString packError = problems.isEmpty() ? QString()
                                                 : problems.first().toObject().value(QLatin1String("error")).toString();
    if (problems.isEmpty() && exitCode == kOystClean && result.value(QLatin1String("clean")).toBool()) {
        a.kind = ScanAnswer::Clean;
        return a;
    }
    if (!firstErr.isEmpty())
        return failed(firstErr);
    if (!packError.isEmpty())
        return failed(packError);
    return failed(found ? QStringLiteral("oysterAV could not finish the scan") : QStringLiteral("oysterAV gave no result"));
}

double scanPercent(const QByteArray &line)
{
    const QJsonObject o = QJsonDocument::fromJson(line.trimmed()).object();
    if (o.value(QLatin1String("event")).toString() != QLatin1String("progress")
        || !o.value(QLatin1String("percent")).isDouble())
        return -1;
    return qBound(0.0, o.value(QLatin1String("percent")).toDouble(), 100.0);
}

QStringList fetchArgs(const QString &url, const QString &to, const QString &source, const QString &sha256)
{
    QStringList a{QStringLiteral("fetch"), url, QStringLiteral("--to"), to,
                  QStringLiteral("--from"), source, QStringLiteral("--json")};
    if (!sha256.isEmpty())
        a << QStringLiteral("--checksum") << QStringLiteral("sha256:") + sha256;
    return a;
}

FetchEvent readFetchLine(const QByteArray &line)
{
    FetchEvent e;
    const QJsonObject o = QJsonDocument::fromJson(line.trimmed()).object();
    const QString kind = o.value(QLatin1String("event")).toString();
    if (kind == QLatin1String("progress")) {
        e.kind = FetchEvent::Progress;
        e.received = o.value(QLatin1String("received")).toInteger(0);
        e.size = o.value(QLatin1String("size")).toInteger(-1);
    } else if (kind == QLatin1String("failed")) {
        e.kind = FetchEvent::Failed;
        e.error = o.value(QLatin1String("error")).toString();
    }
    return e;
}

FetchOutcome fetchOutcome(int exitCode)
{
    switch (exitCode) {
    case kFetchDone: return FetchOutcome::Done;
    case kFetchFailed: return FetchOutcome::Failed;
    case kFetchCancelled: return FetchOutcome::Cancelled;
    // 2 is "not taken", and also what a hauler without `fetch` (before 0.3) answers.
    default: return FetchOutcome::NotTaken;
    }
}

} // namespace uqhandoff
