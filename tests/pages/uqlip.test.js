import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

// logic.js is a QML `.pragma library`; evaluate it as a plain script.
const src = readFileSync(new URL("../../uq/pages/uqlip/logic.js", import.meta.url), "utf8")
    .replace(/^\.pragma library/m, "");
const L = new Function(`${src}; return { problemOf, describe, apps, validApp, textKb, placeIndex, changed, defaultOf };`)();

test("problemOf ignores success and cancel", () => {
    assert.equal(L.problemOf({ code: 0 }), "");
    assert.equal(L.problemOf({ error: "x", cancelled: true }), "");
    assert.equal(L.problemOf({ error: "boom" }), "boom");
    assert.equal(L.problemOf(null), "");
});

test("describe", () => {
    assert.match(L.describe(null), /isn't running/);
    assert.equal(L.describe({ count: 1, pinned: 0, paused: false, enabled: true }), "Recording. 1 item kept.");
    assert.equal(L.describe({ count: 5, pinned: 2, paused: true, enabled: true }), "Paused. 5 items kept, 2 pinned.");
    assert.match(L.describe({ count: 0, enabled: false }), /^Off\./);
});

test("apps are sorted and unique ignoring case", () => {
    const cfg = { privacy: { ignore_apps: ["keepassxc", "Bitwarden", "KeePassXC"] } };
    assert.deepEqual(L.apps(cfg), ["Bitwarden", "keepassxc"]);
    assert.deepEqual(L.apps(null), []);
});

test("validApp follows page.toml", () => {
    assert.ok(L.validApp("org.keepassxc.KeePassXC"));
    assert.ok(L.validApp("Proton Pass"));
    assert.ok(!L.validApp("-rf"));
    assert.ok(!L.validApp(""));
    assert.ok(!L.validApp("a".repeat(65)));
});

test("textKb", () => {
    assert.equal(L.textKb({ privacy: { max_text_bytes: 2048 } }), 2);
    assert.equal(L.textKb(null), 1024);
});

test("placeIndex falls back to the centre", () => {
    assert.equal(L.placeIndex({ popup: "island" }), 1);
    assert.equal(L.placeIndex({ popup: "centre" }), 0);
    assert.equal(L.placeIndex({ popup: "moon" }), 0);
    assert.equal(L.placeIndex(null), 0);
});

test("changed names the default of each setting that isn't at it", () => {
    const defaults = { enabled: true, max_items: 200, max_entry_mb: 16, expire_hours: 0, clear_on_login: false, popup: "centre",
        privacy: { skip_secret_looking: true, max_text_bytes: 1048576, ignore_apps: [] } };
    assert.deepEqual({ ...L.changed({ ...defaults, defaults }) }, {});
    const now = { ...defaults, max_items: 50, popup: "island", privacy: { ...defaults.privacy, skip_secret_looking: false, max_text_bytes: 2048 }, defaults };
    assert.deepEqual({ ...L.changed(now) }, { max_items: "200", popup: "In the centre of the screen", skip_secret_looking: "On", max_text_kb: "1024" });
    assert.equal(L.defaultOf(now, "skip_secret_looking"), true);
    assert.equal(L.defaultOf(now, "max_text_kb"), 1024);
    assert.equal(L.defaultOf(now, "popup"), "centre");
    assert.deepEqual({ ...L.changed({ max_items: 5 }) }, {});
    assert.deepEqual({ ...L.changed(null) }, {});
});
