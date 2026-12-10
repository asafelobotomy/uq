// uq-handoff 1.0.0
// Handing a job to the uQ app that owns it, for Qt apps: a virus check to oysterAV
// (`oyst-cli scan`) and a download to hauler (`hauler fetch`). Only the contract lives here
// (paths, exit codes, how the answer reads); running the program stays the app's. The same as
// uq_handoff.rs. Vendored unchanged from uQ's native/uq-handoff; needs Qt Core.
#pragma once

#include <QByteArray>
#include <QString>
#include <QStringList>

namespace uqhandoff {

inline constexpr auto kOystCli = "/usr/bin/oyst-cli";
inline constexpr auto kOystPackage = "oysterav";
// Exit codes (oysterAV's docs/cli/gui-contract.md).
inline constexpr int kOystClean = 0;
inline constexpr int kOystThreats = 1;
inline constexpr int kOystError = 2;
inline constexpr int kOystBusy = 3;
inline constexpr int kOystNoPack = 5; // the required pack (ClamAV) is missing
// oysterAV runs one job at a time: when busy, ask again this often, this many times (5 min).
inline constexpr int kOystBusyDelayMs = 5000;
inline constexpr int kOystBusyTries = 60;
// What the person is told when oysterAV isn't installed.
QString oystMissing();

// $<envVar> when set (tests, odd installs), else oyst-cli on PATH; empty when there is none.
QString oystCli(const char *envVar);

struct Finding {
    QString path;
    QString threat;
};

struct ScanAnswer {
    enum Kind { Clean, Threats, Failed, Busy } kind = Failed;
    QList<Finding> findings;
    QString reason; // Failed: why, in at most 300 characters
    // The threat names, each once, joined with ", ".
    QString threatNames() const;
};

// Reads a finished `oyst-cli scan --ndjson` run (exitCode -1: it crashed or never ran). Only exit
// 0 with clean: true is clean; exit 1 is threats even when none is named; anything else could
// not check. The reason shown is the first stderr line, else the first pack error.
ScanAnswer readScan(int exitCode, const QByteArray &out, const QByteArray &err);
// The percent of a progress line, 0 to 100, or -1.
double scanPercent(const QByteArray &line);

inline constexpr auto kHauler = "hauler";
inline constexpr int kFetchDone = 0;
inline constexpr int kFetchFailed = 1;
inline constexpr int kFetchNotTaken = 2;
inline constexpr int kFetchCancelled = 3;

// `fetch URL --to FILE --from SOURCE --json [--checksum sha256:HEX]`.
QStringList fetchArgs(const QString &url, const QString &to, const QString &source,
                      const QString &sha256 = QString());

struct FetchEvent {
    enum Kind { Other, Progress, Failed } kind = Other;
    qint64 received = 0;
    qint64 size = -1; // -1: not known
    QString error;
};
FetchEvent readFetchLine(const QByteArray &line);

enum class FetchOutcome { Done, NotTaken, Cancelled, Failed };
// From `hauler fetch`'s exit code (-1: it crashed or never ran).
FetchOutcome fetchOutcome(int exitCode);

} // namespace uqhandoff
