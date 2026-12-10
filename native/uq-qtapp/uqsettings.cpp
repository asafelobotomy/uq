// uq-qtapp 1.0.0
#include "uqsettings.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QRegularExpression>
#include <QSaveFile>

namespace uqsettings {

const Key *find(const QList<Key> &keys, const QString &name)
{
    for (const Key &k : keys)
        if (k.name == name)
            return &k;
    return nullptr;
}

QString xdgDir(const char *var, const QString &fallback)
{
    const QString v = qEnvironmentVariable(var);
    return QDir::isAbsolutePath(v) ? v : QDir::homePath() + fallback;
}

QString configPath(const char *envVar, const QString &app)
{
    const QString env = qEnvironmentVariable(envVar);
    if (!env.isEmpty())
        return env;
    return xdgDir("XDG_CONFIG_HOME", QStringLiteral("/.config")) + '/' + app + QStringLiteral("/config.json");
}

QString expandHome(const QString &path)
{
    if (path == QLatin1String("~"))
        return QDir::homePath();
    if (path.startsWith(QLatin1String("~/")))
        return QDir::homePath() + path.mid(1);
    return path;
}

Settings::Settings(const QList<Key> &keys, QString path) : m_keys(keys), m_path(std::move(path)) { load(); }

QVariant Settings::parse(const Key &key, const QString &raw, QString *error)
{
    const QString v = raw.trimmed();
    if (key.type == QLatin1String("bool")) {
        static const QStringList yes = {"true", "on", "yes", "1"};
        static const QStringList no = {"false", "off", "no", "0"};
        if (yes.contains(v.toLower()))
            return true;
        if (no.contains(v.toLower()))
            return false;
        *error = QStringLiteral("%1 is on or off (true/false), not \"%2\"").arg(key.name, raw);
        return {};
    }
    if (key.type == QLatin1String("choice")) {
        if (key.choices.contains(v))
            return v;
        *error = QStringLiteral("%1 is one of %2").arg(key.name, key.choices.join(QStringLiteral(", ")));
        return {};
    }
    if (key.type == QLatin1String("int")) {
        static const QRegularExpression digits(QStringLiteral("^[0-9]{1,7}$"));
        bool ok = false;
        const int n = v.toInt(&ok);
        if (ok && digits.match(v).hasMatch() && n >= key.min && n <= key.max)
            return n;
        *error = QStringLiteral("%1 is a whole number from %2 to %3, not \"%4\"")
                     .arg(key.name)
                     .arg(key.min)
                     .arg(key.max)
                     .arg(raw);
        return {};
    }
    static const QRegularExpression upward(QStringLiteral("(^|/)\\.\\.(/|$)"));
    if (!QRegularExpression(key.pattern).match(v).hasMatch() || upward.match(v).hasMatch()) {
        *error = QStringLiteral("\"%1\" is not a valid %2").arg(raw, key.name);
        return {};
    }
    return v;
}

void Settings::load()
{
    m_values = {};
    QFile f(m_path);
    if (!f.open(QIODevice::ReadOnly) || f.size() > 64 * 1024)
        return;
    const QJsonObject in = QJsonDocument::fromJson(f.readAll()).object();
    for (const Key &k : m_keys) {
        const QJsonValue v = in.value(k.name);
        QString raw;
        if (v.isBool())
            raw = v.toBool() ? QStringLiteral("true") : QStringLiteral("false");
        else if (v.isDouble())
            raw = QString::number(qint64(v.toDouble()));
        else if (v.isString())
            raw = v.toString();
        else
            continue;
        QString err;
        const QVariant ok = parse(k, raw, &err);
        if (ok.isValid())
            m_values.insert(k.name, QJsonValue::fromVariant(ok));
    }
}

QVariant Settings::value(const QString &key) const
{
    const Key *k = find(m_keys, key);
    if (!k)
        return {};
    const QJsonValue v = m_values.value(key);
    if (v.isUndefined())
        return k->fallback;
    return k->type == QLatin1String("int") ? QVariant(v.toInt()) : v.toVariant();
}

QString Settings::save() const
{
    QDir().mkpath(QFileInfo(m_path).absolutePath());
    QSaveFile f(m_path);
    if (!f.open(QIODevice::WriteOnly))
        return QStringLiteral("can't write %1: %2").arg(m_path, f.errorString());
    f.write(QJsonDocument(m_values).toJson(QJsonDocument::Indented));
    if (!f.commit())
        return QStringLiteral("can't write %1: %2").arg(m_path, f.errorString());
    return {};
}

QString Settings::set(const QString &key, const QString &raw)
{
    const Key *k = find(m_keys, key);
    if (!k)
        return QStringLiteral("unknown setting \"%1\"").arg(key);
    load();
    QString err;
    const QVariant v = parse(*k, raw, &err);
    if (!v.isValid())
        return err;
    m_values.insert(key, QJsonValue::fromVariant(v));
    return save();
}

QString Settings::reset(const QString &key)
{
    if (!find(m_keys, key))
        return QStringLiteral("unknown setting \"%1\"").arg(key);
    load();
    m_values.remove(key);
    return save();
}

QJsonObject Settings::describe() const
{
    QJsonArray list;
    for (const Key &k : m_keys) {
        QJsonObject o{{"key", k.name},
                      {"type", k.type},
                      {"default", QJsonValue::fromVariant(k.fallback)},
                      {"value", QJsonValue::fromVariant(value(k.name))},
                      {"set", m_values.contains(k.name)},
                      {"help", k.help}};
        if (!k.choices.isEmpty())
            o.insert("choices", QJsonArray::fromStringList(k.choices));
        if (k.type == QLatin1String("int")) {
            o.insert("min", k.min);
            o.insert("max", k.max);
        }
        list.append(o);
    }
    return {{"settings", list}, {"path", m_path}};
}

} // namespace uqsettings
