// uq-qtapp 1.0.0
// Whether an app is the default for its file types (mimeapps.list), and making it so: only the
// user's file is ever written, and every other line in it is kept. Vendored unchanged from uQ's
// native/uq-qtapp; needs Qt Core.
#pragma once

#include <QJsonObject>
#include <QList>
#include <QPair>
#include <QString>
#include <QStringList>

namespace uqmimeapps {

/// $XDG_CONFIG_HOME/mimeapps.list (the host's inside a Flatpak), else ~/.config/mimeapps.list.
QString userPath();
/// The files after the user's: $XDG_CONFIG_DIRS/mimeapps.list, then the system's.
QStringList systemPaths();

/// The default app for one type: the first `[Default Applications]` entry naming it, user
/// file first. Empty when none is set.
QString defaultFor(const QString &mime, const QString &user, const QStringList &system);

/// `{desktop_id, types, ours, default (all ours), others: {id: count}}`, plus one entry per
/// `named` pair: {"video", "video/mp4"} adds "video": the default app for video/mp4.
QJsonObject status(const QStringList &types, const QString &desktopId,
                   const QList<QPair<QString, QString>> &named, const QString &user,
                   const QStringList &system);

/// Makes `desktopId` the default for every one of `types`, in the user's file only. Returns an
/// error message or an empty string.
QString makeDefault(const QStringList &types, const QString &desktopId, const QString &user);

/// The text of a mimeapps.list with `types` set to `id` under [Default Applications].
QString withDefaults(const QString &text, const QStringList &types, const QString &id);

} // namespace uqmimeapps
