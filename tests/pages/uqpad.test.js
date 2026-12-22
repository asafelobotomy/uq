import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

// logic.js is a QML `.pragma library`; evaluate it as a plain script.
const src = readFileSync(new URL("../../uq/pages/uqpad/logic.js", import.meta.url), "utf8")
    .replace(/^\.pragma library/m, "");
const L = new Function(`${src}; return { problemOf, describe, pausedByHand, classes, validClass, number,
    CONFIRM, CONFIRM_LABELS, confirmIndex, OSK_AUTO, OSK_AUTO_LABELS, oskAutoIndex, BUTTONS, radialRing,
    radialFree, radialFull, radialWhere, validCommand, changed, defaultOf };`)();
const toml = readFileSync(new URL("../../uq/pages/uqpad/page.toml", import.meta.url), "utf8");

test("problemOf ignores success and cancel", () => {
    assert.equal(L.problemOf({ code: 0 }), "");
    assert.equal(L.problemOf({ error: "x", cancelled: true }), "");
    assert.equal(L.problemOf({ error: "boom" }), "boom");
});

test("describe says who is connected and who has the controller", () => {
    assert.match(L.describe(null), /isn't running/);
    assert.match(L.describe({ pads: [], paused: false }), /^No controller connected\. Plug one in/);
    assert.equal(L.describe({ pads: ["Xbox Wireless Controller"], paused: false }),
        "Connected: Xbox Wireless Controller. It is driving the desktop.");
    assert.match(L.describe({ pads: ["A", "B"], paused: true, why: "game" }), /^Connected: A, B\. Left to the game/);
    assert.match(L.describe({ pads: ["A"], paused: true, why: "off" }), /switched off/);
    assert.match(L.describe({ pads: ["A"], paused: true, why: "you" }), /Paused\.$/);
});

test("only a pause by hand offers to resume", () => {
    assert.equal(L.pausedByHand({ paused: true, why: "you" }), true);
    assert.equal(L.pausedByHand({ paused: true, why: "game" }), false);
    assert.equal(L.pausedByHand(null), false);
});

test("class lists are sorted and unique ignoring case", () => {
    assert.deepEqual(L.classes(["retroarch", "Cemu", "RetroArch"]), ["Cemu", "retroarch"]);
    assert.deepEqual(L.classes(undefined), []);
});

test("validClass and number follow page.toml's patterns", () => {
    const cls = new RegExp(toml.match(/name = "class", pattern = "([^"]+)"/)[1].replace(/\\\\/g, "\\"));
    for (const name of ["steam_app_620", "org.libretro.RetroArch", "My Game", "game.exe"]) {
        assert.ok(L.validClass(name), name);
        assert.ok(cls.test(name), name);
    }
    for (const name of ["", " ", "-x", "a;b", "x".repeat(129)])
        assert.ok(!L.validClass(name), JSON.stringify(name));
    const value = new RegExp(toml.match(/name = "value", pattern = "([^"]+)"/)[1]);
    for (const v of [0.4, 1, 1.25, 3, 0.18]) {
        assert.match(L.number(v), /^\d\.\d\d$/);
        assert.ok(value.test(L.number(v)), L.number(v));
    }
    assert.equal(L.number(0.30000000000000004), "0.30");
});

test("confirm choices line up with their labels", () => {
    assert.equal(L.CONFIRM.length, L.CONFIRM_LABELS.length);
    assert.equal(L.confirmIndex({ confirm: "east" }), 2);
    assert.equal(L.confirmIndex({ confirm: "sideways" }), 0);
    assert.equal(L.confirmIndex(null), 0);
    const value = new RegExp(toml.match(/name = "value", pattern = "([^"]+)"/)[1]);
    for (const c of L.CONFIRM)
        assert.ok(value.test(c), c);
});

test("on-screen keyboard choices default to controller use", () => {
    assert.equal(L.OSK_AUTO.length, L.OSK_AUTO_LABELS.length);
    assert.equal(L.oskAutoIndex(null), 1);
    assert.equal(L.oskAutoIndex({ osk_auto: "always" }), 2);
    assert.equal(L.oskAutoIndex({ osk_auto: "odd" }), 1);
    const key = new RegExp(toml.match(/name = "key", pattern = "([^"]+)"/)[1]);
    assert.ok(key.test("osk_auto"));
    const value = new RegExp(toml.match(/name = "value", pattern = "([^"]+)"/)[1]);
    for (const c of L.OSK_AUTO)
        assert.ok(value.test(c), c);
});

test("the button reference has no empty rows", () => {
    assert.ok(L.BUTTONS.length >= 4);
    for (const [title, rows] of L.BUTTONS) {
        assert.ok(title.length > 0 && rows.length > 0);
        for (const [buttons, what] of rows)
            assert.ok(buttons.length > 0 && what.length > 0);
    }
});

test("uqRadial: free choices leave out what is on the ring, places read as words", () => {
    const listing = {
        ring: [{ id: "appmenu" }, { id: "app:x.desktop" }],
        actions: [{ id: "appmenu" }, { id: "mute" }],
        apps: [{ id: "app:x.desktop" }, { id: "app:y.desktop" }],
        max: 2
    };
    assert.deepEqual(L.radialFree(listing, "actions").map(a => a.id), ["mute"]);
    assert.deepEqual(L.radialFree(listing, "apps").map(a => a.id), ["app:y.desktop"]);
    assert.equal(L.radialFull(listing), true);
    assert.equal(L.radialFull(null), false);
    assert.deepEqual(L.radialRing(null), []);
    assert.equal(L.radialWhere(0, 8), "top");
    assert.equal(L.radialWhere(2, 8), "right");
    assert.equal(L.radialWhere(1, 4), "right");
    assert.equal(L.radialWhere(7, 8), "top left");
});

test("uqRadial items and commands match page.toml's pattern", () => {
    const item = new RegExp(toml.match(/name = "item", pattern = "([^"]+)"/)[1].replace(/\\\\/g, "\\"));
    for (const it of ["appmenu", "screenshot-screen", "app:org.kde.dolphin.desktop", "cmd:kyko --hold htop"])
        assert.ok(item.test(it), it);
    for (const it of ["-x", "app:", "app:../x", "cmd:", "Appmenu"])
        assert.ok(!item.test(it), it);
    assert.ok(L.validCommand(" kyko "));
    assert.ok(!L.validCommand("  "));
    assert.ok(!L.validCommand("a\nb"));
});

test("changed names the default of each setting that isn't at it", () => {
    const defaults = { enabled: true, pointer_speed: 1, scroll_speed: 1, deadzone: 0.18, confirm: "auto", pause_in_games: true, osk_auto: "pad", radial: ["a", "b"] };
    assert.deepEqual({ ...L.changed({ ...defaults, defaults }) }, {});
    const now = { ...defaults, deadzone: 0.3, confirm: "east", pause_in_games: false, radial: ["b"], defaults };
    assert.deepEqual({ ...L.changed(now) }, { deadzone: "0.18", confirm: "Automatic (B on Nintendo pads, A on others)", pause_in_games: "On", radial: "" });
    assert.equal(L.defaultOf(now, "deadzone"), "0.18");
    assert.deepEqual({ ...L.changed(null) }, {});
});
