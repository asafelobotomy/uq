#pragma once

#include <QDir>
#include <QFile>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>

#include <cstdio>

// A shipped theme variant's tokens.json, as uqd renders it (uq-core's golden files).
inline QString golden(const QString &variant)
{
    return QStringLiteral(UQ_GOLDEN_DIR "/") + variant + QStringLiteral("/tokens.json");
}

inline QStringList goldenVariants()
{
    QStringList out;
    for (const QString &v : QDir(QStringLiteral(UQ_GOLDEN_DIR)).entryList(QDir::Dirs | QDir::NoDotAndDotDot)) {
        if (QFile::exists(golden(v)))
            out << v;
    }
    return out;
}

inline QByteArray read(const QString &path)
{
    QFile f(path);
    return f.open(QIODevice::ReadOnly) ? f.readAll() : QByteArray();
}

// Replace `dir`/tokens.json in one step, as uqd does.
inline bool writeTokens(const QTemporaryDir &dir, const QByteArray &json)
{
    const QString next = dir.filePath(QStringLiteral("tokens.json.new"));
    QFile f(next);
    if (!f.open(QIODevice::WriteOnly) || f.write(json) != json.size())
        return false;
    f.close();
    return std::rename(next.toLocal8Bit().constData(), dir.filePath(QStringLiteral("tokens.json")).toLocal8Bit().constData())
        == 0;
}
