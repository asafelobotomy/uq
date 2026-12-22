// Tests for uq-diag.js: node --test native/uq-diag/test/uq-diag.test.mjs
// Each crash is a real one, in a program of its own.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { EventEmitter } from 'node:events';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const kit = fileURLToPath(new URL('../uq-diag.js', import.meta.url));
const diag = createRequire(import.meta.url)(kit);

function run(t, code, env = {}, stderr = 'pipe') {
  const state = fs.mkdtempSync(path.join(os.tmpdir(), 'uq-diag-'));
  t.after(() => fs.rmSync(state, { recursive: true }));
  const { JOURNAL_STREAM: _, ...own } = process.env;
  const r = spawnSync(process.execPath, ['-e', `const diag = require(${JSON.stringify(kit)}).init('demo', '1.2.3');\n${code}`],
    { env: { ...own, XDG_STATE_HOME: state, ...env }, encoding: 'utf8', stdio: ['ignore', 'pipe', stderr] });
  const dir = path.join(state, 'uq', 'crashes');
  const records = fs.existsSync(dir)
    ? fs.readdirSync(dir).map((d) => JSON.parse(fs.readFileSync(path.join(dir, d, 'crash.json'), 'utf8'))) : [];
  return { ...r, records };
}

test('lines, codes and the crash folder', () => {
  assert.equal(diag.formatLine(4, 'a', '[A-001] x\ny\n', true), '<4>a: [A-001] x\n<4>  y');
  assert.equal(diag.formatLine(3, 'a', 'x', false), 'a: x');
  assert.equal(diag.codeIn('demo[DEMO-010] gone'), 'DEMO-010');
  assert.equal(diag.codeIn('arr[3] [ab-123]'), '');
  assert.equal(diag.crashDir({ HOME: '/home/a', XDG_STATE_HOME: 'relative' }), '/home/a/.local/state/uq/crashes');
  assert.equal(diag.crashDir({ XDG_STATE_HOME: '/s' }), '/s/uq/crashes');
});

test('a warning goes to the journal at its level', (t) => {
  // stderr is a file here, and JOURNAL_STREAM names it.
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'uq-diag-')), 'err');
  t.after(() => fs.rmSync(path.dirname(file), { recursive: true }));
  const fd = fs.openSync(file, 'w');
  const st = fs.fstatSync(fd);
  const r = run(t, "diag.warn('[DEMO-001] x')", { JOURNAL_STREAM: `${st.dev}:${st.ino}` }, fd);
  assert.equal(fs.readFileSync(file, 'utf8'), '<4>demo: [DEMO-001] x\n');
  // The variable alone isn't the journal: something else reads this program's stderr.
  assert.equal(run(t, "diag.warn('[DEMO-001] x')", { JOURNAL_STREAM: '1:2' }).stderr, 'demo: [DEMO-001] x\n');
  assert.deepEqual(r.records, []);
});

test('an error nothing caught leaves a record, and Node ends as before', (t) => {
  for (const code of ["throw new TypeError('a \"b\"')", "Promise.reject(new TypeError('a \"b\"'))"]) {
    const r = run(t, code);
    assert.equal(r.status, 1);
    assert.match(r.stderr, /\[CRASH-004\] demo stopped on an internal error/);
    assert.equal(r.records.length, 1);
    const [rec] = r.records;
    assert.deepEqual([rec.program, rec.version, rec.message, rec.thread], ['demo', '1.2.3', 'TypeError: a "b"', 'main']);
    assert.match(rec.backtrace, /TypeError/);
  }
});

test('the same error again is recorded once', (t) => {
  const r = run(t, "for (const x of [1, 2, 3]) diag.recordCrash(new Error(String(x)))");
  assert.equal(r.records.length, 1);
});

test('a closed pipe is no crash', (t) => {
  assert.deepEqual(run(t, "throw Object.assign(new Error('x'), { code: 'EPIPE' })").records, []);
});

test("an app's own handler still runs, after the record", (t) => {
  const r = run(t, "process.on('uncaughtException', () => process.exit(7)); throw new Error('x')");
  assert.equal(r.status, 7);
  assert.equal(r.records.length, 1);
});

test('a window that crashed is recorded; one that was closed is not', async (t) => {
  const state = fs.mkdtempSync(path.join(os.tmpdir(), 'uq-diag-'));
  t.after(() => { delete process.env.XDG_STATE_HOME; fs.rmSync(state, { recursive: true }); });
  process.env.XDG_STATE_HOME = state;
  const crashes = () => { try { return fs.readdirSync(path.join(state, 'uq', 'crashes')).length; } catch { return 0; } };
  const later = () => new Promise((done) => setTimeout(done, 60));
  const app = new EventEmitter();
  diag.init('demo', '1').watchApp(app, 20);
  app.emit('render-process-gone', {}, {}, { reason: 'clean-exit', exitCode: 0 });
  await later();
  assert.equal(crashes(), 0);
  app.emit('render-process-gone', {}, {}, { reason: 'crashed', exitCode: 139 });
  await later();
  assert.equal(crashes(), 1);
  const [folder] = fs.readdirSync(path.join(state, 'uq', 'crashes')).map((d) => path.join(state, 'uq', 'crashes', d));
  assert.deepEqual([folder, path.join(folder, 'crash.json')].map((p) => fs.statSync(p).mode & 0o777), [0o700, 0o600]); // only its owner reads it
  // The app is on its way out: its helpers stopping is part of that.
  app.emit('child-process-gone', {}, { type: 'GPU', reason: 'launch-failed', exitCode: 1002 });
  app.emit('before-quit');
  await later();
  assert.equal(crashes(), 1);
});
