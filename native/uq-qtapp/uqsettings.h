// uq-qtapp 1.0.0
// A native Qt app's settings: one JSON file (~/.config/<app>/config.json) that the window, the
// CLI (`<app> config ...`) and uQ Settings' page all read and write. Only known keys with valid
// values are ever written; a bad or missing file means the defaults. The app keeps its own list
// of keys. Vendored unchanged from uQ's native/uq-qtapp; needs Qt Core.
#pragma once

#include <QJsonObject>
#include <QList>
#include <QString>
#include <QStringList>
#include <QVariant>

namespace uqsettings {

struct Key {
    QString name;
    QString type;        // "bool", "choice", "int" or "text"
    QVariant fallback;   // the default
    QStringList choices; // for "choice"
    QString pattern;     // for "text": the whole value must match
    QString help;
    int min = 0; // for "int"
    int max = 0;
};

const Key *find(const QList<Key> &keys, const QString &name);

/// $<var> when it is an absolute path, else $HOME + fallback ("/.config").
QString xdgDir(const char *var, const QString &fallback);
/// $<envVar>, else $XDG_CONFIG_HOME/<app>/config.json, else ~/.config/<app>/config.json.
QString configPath(const char *envVar, const QString &app);
/// "~/x" -> "$HOME/x"; anything else unchanged.
QString expandHome(const QString &path);

class Settings {
public:
    /// `keys` must outlive the Settings (the app's static list).
    Settings(const QList<Key> &keys, QString path);

    /// Re-reads the file. Unknown keys and bad values are dropped (their defaults apply).
    void load();
    QVariant value(const QString &key) const;
    bool boolean(const QString &key) const { return value(key).toBool(); }
    QString text(const QString &key) const { return value(key).toString(); }
    int number(const QString &key) const { return value(key).toInt(); }

    /// Checks and stores one value (as typed on the command line: "true"/"false" for a bool).
    /// Returns an error message, or an empty string when it was saved.
    QString set(const QString &key, const QString &raw);
    /// Takes the key out of the file, so its default applies again.
    QString reset(const QString &key);

    /// `{settings: [{key, type, default, value, set, choices?, min?, max?, help}], path}`.
    QJsonObject describe() const;
    QString path() const { return m_path; }

    /// The value parsed and checked for `key`, or an invalid QVariant with `error` set. A text
    /// value never holds a ".." path part.
    static QVariant parse(const Key &key, const QString &raw, QString *error);

private:
    QString save() const;
    const QList<Key> &m_keys;
    QString m_path;
    QJsonObject m_values;
};

} // namespace uqsettings
