// Whether a Settings page still waits for its first answers. A built-in page reads through its
// models (objects with `stateJson` and `busy`, from model_core.rs, busy from the moment they are
// made until their first read is back); a plugin page (PluginPage) says `loading` while its app
// hasn't answered. Used by PageCache (hold a page back until it has read) and PageWarmer (one
// page reading in the background at a time).
.pragma library

/// The page models inside `item`, found once when the page is made (a model made later, in a tab
/// that loads on demand, isn't waited for).
function models(item) {
    const out = [];
    const seen = new Set();
    function visit(o, depth) {
        if (!o || depth > 10 || seen.has(o))
            return;
        seen.add(o);
        if (typeof o.stateJson === "string" && typeof o.busy === "boolean")
            out.push(o);
        // Only into Items: a model's own lists and properties are not pages.
        if (o.children === undefined)
            return;
        for (let i = 0; i < o.resources.length; i++)
            visit(o.resources[i], depth + 1);
        for (let i = 0; i < o.children.length; i++)
            visit(o.children[i], depth + 1);
    }
    visit(item, 0);
    return out;
}

/// `entry` is `{item, models}`: true while any of its models is busy or its plugin page waits.
function loading(entry) {
    if (!entry || !entry.item)
        return false;
    if (entry.item.loading === true)
        return true;
    for (const m of entry.models) {
        try {
            if (m.busy)
                return true;
        } catch (e) {
            // A model destroyed with its tab.
        }
    }
    return false;
}
