.pragma library
// The words on Problems › Drive health: sizes, ages and what a drive holds, from
// uq_core::drive_health's reports.

// "256 GB", "1.0 TB", as drives are sold.
function sizeText(bytes) {
    const gb = bytes / 1e9;
    return gb >= 1000 ? (gb / 1000).toFixed(1) + " TB" : Math.round(gb) + " GB";
}
function kindText(k) {
    return k === "hdd" ? "hard disk" : (k === "ssd" ? "SSD" : "drive");
}
// "3 days", "14 months", "2.5 years" of being switched on.
function hoursText(h) {
    const days = h / 24;
    if (days < 2)
        return h === 1 ? "1 hour" : h + " hours";
    if (days < 60)
        return Math.round(days) + " days";
    if (days < 730)
        return Math.round(days / 30.4) + " months";
    return (days / 365).toFixed(1) + " years";
}
function known(v) {
    return v !== undefined && v !== null;
}
function levelText(l) {
    switch (l) {
    case "failing":
        return "Failing";
    case "watch":
        return "Needs a look";
    case "good":
        return "Healthy";
    }
    return "Not known";
}
function placeText(d) {
    const holds = (d.holds || []).slice(0, 3).map(p => p === "/" ? "the system" : p);
    const more = (d.holds || []).length - holds.length;
    return sizeText(d.size) + " " + kindText(d.kind)
        + (holds.length > 0 ? " · holds " + holds.join(", ") + (more > 0 ? " and " + more + " more" : "") : "");
}
function factsText(d) {
    const out = [];
    if (known(d.temp_c))
        out.push(d.temp_c + " °C");
    if (known(d.hours))
        out.push("switched on for " + hoursText(d.hours) + " in all");
    if (known(d.percent_used))
        out.push(d.percent_used + "% of its life used");
    if (known(d.bad_sectors) && d.bad_sectors === 0)
        out.push("no bad spots");
    return out.join(" · ");
}
