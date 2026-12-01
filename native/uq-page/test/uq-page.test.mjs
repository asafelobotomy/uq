// node --test native/uq-page/test/
import test from "node:test";
import assert from "node:assert/strict";
import { loadLogic } from "../../../templates/settings-page-tests/load-logic.mjs";

const U = loadLogic(new URL("../uq-page.js", import.meta.url));

test("isCancelled is true only for a cancelled answer", () => {
  assert.equal(U.isCancelled({ cancelled: true }), true);
  for (const r of [null, undefined, {}, { cancelled: false }, { cancelled: "yes" }, { error: "x" }, "cancelled"])
    assert.equal(U.isCancelled(r), false);
});

test("isObject takes plain objects only", () => {
  assert.equal(U.isObject({}), true);
  for (const v of [null, undefined, [], "x", 3, true])
    assert.equal(U.isObject(v), false);
});

test("plural picks the word for exactly one", () => {
  assert.equal(U.plural(1, "file", "files"), "1 file");
  assert.equal(U.plural(0, "file", "files"), "0 files");
  assert.equal(U.plural(12, "file", "files"), "12 files");
});

test("clip makes anything short, single-line text", () => {
  assert.equal(U.clip("plain"), "plain");
  assert.equal(U.clip(null), "");
  assert.equal(U.clip(undefined), "");
  assert.equal(U.clip(42), "42");
  assert.equal(U.clip("a\nb\tc\u007f"), "a b c ");
  assert.equal(U.clip("abcdef", 4), "abc…");
  assert.equal(U.clip("abcd", 4), "abcd");
  assert.equal(U.clip("x".repeat(300)).length, 200);
  assert.equal(U.clip("x".repeat(300), 0).length, 200, "no limit means 200");
});

test("withNote sets or removes a note and never changes the object it was given", () => {
  const notes = { a: "one" };
  const set = U.withNote(notes, "b", "two");
  assert.deepEqual(set, { a: "one", b: "two" });
  assert.deepEqual(notes, { a: "one" });
  assert.notEqual(set, notes);
  assert.deepEqual(U.withNote(set, "a", null), { b: "two" });
  assert.deepEqual(U.withNote(set, "a", undefined), { b: "two" });
  assert.deepEqual(U.withNote(set, "a", ""), { a: "", b: "two" });
  assert.deepEqual(U.withNote(null, "a", "x"), { a: "x" });
});
