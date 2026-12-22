import QtQuick
import "../../services"
import "../../logic/badges.js" as Badges
import "../../logic/work.js" as Work

// An app whose launcher badge turns urgent marks its windows' tabs with the dot a notification
// gives them, until one of them is focused.
Connections {
    required property var root
    property var seen: ({})
    target: Bridge
    function onBadgesChanged() {
        var ids = Badges.newlyUrgent(seen, Bridge.badges);
        seen = Bridge.badges;
        var hits = root.windows.filter(function (w) {
            var id = root.appOf(w.cls).id;
            return ids.some(function (u) { return u.toLowerCase() === id.toLowerCase(); });
        }).map(function (w) { return w.address; });
        if (hits.length > 0)
            root.alerts = Work.withAlerts(root.alerts, hits, root.activeAddr());
    }
}
