"""Tests for uq_diag.py: python3 -m unittest discover -s native/uq-diag/test

Each crash is a real one, in a program of its own."""

import importlib.util
import json
import logging
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

KIT = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("uq_diag", KIT / "uq_diag.py")
uq_diag = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(uq_diag)

START = "import uq_diag, logging, sys, threading, os\nuq_diag.init('demo', '1.2.3')\n"


class Lines(unittest.TestCase):
    def test_lines_follow_the_output(self):
        line = uq_diag.format_line
        self.assertEqual(line(logging.WARNING, "a", "[A-001] x", True), "<4>a: [A-001] x")
        self.assertEqual(line(logging.ERROR, "a", "x\ny\n", True), "<3>a: x\n<3>  y")
        self.assertEqual(line(logging.WARNING, "a", "x", False), " WARN a: x")

    def test_codes(self):
        self.assertEqual(uq_diag.code_in("demo[DEMO-010] gone"), "DEMO-010")
        self.assertEqual(uq_diag.code_in("arr[3] [ab-123]"), "")

    def test_crash_dir(self):
        env = {"HOME": "/home/a", "XDG_STATE_HOME": "relative"}
        self.assertEqual(uq_diag.crash_dir(env), Path("/home/a/.local/state/uq/crashes"))
        self.assertEqual(uq_diag.crash_dir({"XDG_STATE_HOME": "/s"}), Path("/s/uq/crashes"))


class Programs(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.crashes = Path(self.tmp.name) / "uq/crashes"

    def run_app(self, code, *, journal=False, **env):
        out = tempfile.TemporaryFile("w+")
        self.addCleanup(out.close)
        if journal:
            st = os.fstat(out.fileno())
            env["JOURNAL_STREAM"] = f"{st.st_dev}:{st.st_ino}"
        env = {**os.environ, "XDG_STATE_HOME": self.tmp.name, "PYTHONPATH": str(KIT), **env}
        env.setdefault("PYTHONDONTWRITEBYTECODE", "1")
        if "JOURNAL_STREAM" not in env:
            env.pop("JOURNAL_STREAM", None)
        r = subprocess.run(
            [sys.executable, "-c", START + code], env=env, stderr=out, stdout=subprocess.PIPE, text=True
        )
        out.seek(0)
        r.stderr = out.read()
        return r

    def records(self):
        return [json.loads(p.read_text()) for p in sorted(self.crashes.glob("*/crash.json"))]

    def test_logging(self):
        warn = "logging.getLogger('x').warning('[DEMO-001] %s', 1)"
        self.assertEqual(self.run_app(warn, journal=True).stderr, "<4>demo: [DEMO-001] 1\n")
        # The variable alone isn't the journal: something else reads this program's stderr.
        self.assertEqual(self.run_app(warn, JOURNAL_STREAM="1:2").stderr, " WARN demo: [DEMO-001] 1\n")
        self.assertEqual(self.records(), [])
        self.assertEqual(list(self.crashes.iterdir()), [], "a clean exit leaves nothing")

    def test_an_exception(self):
        r = self.run_app("raise ValueError('a \"b\"')")
        self.assertEqual(r.returncode, 1)
        self.assertIn("[CRASH-004] demo stopped on an internal error", r.stderr)
        self.assertIn("Traceback", r.stderr)
        (rec,) = self.records()
        self.assertEqual(
            (rec["program"], rec["version"], rec["message"], rec["thread"]),
            ("demo", "1.2.3", 'ValueError: a "b"', "MainThread"),
        )
        self.assertEqual(rec["location"], "<string>:3")
        self.assertIn("Traceback", rec["backtrace"])

    def test_a_record_is_private(self):
        self.run_app("raise ValueError('x')")
        (record,) = self.crashes.glob("*/crash.json")
        self.assertEqual(record.stat().st_mode & 0o777, 0o600)
        self.assertEqual(record.parent.stat().st_mode & 0o777, 0o700)

    def test_a_thread(self):
        r = self.run_app("t = threading.Thread(target=lambda: 1 / 0, name='worker')\nt.start(); t.join()")
        self.assertEqual(r.returncode, 0)
        (rec,) = self.records()
        self.assertEqual(rec["thread"], "worker")
        self.assertIn("ZeroDivisionError", rec["message"])

    def test_the_same_error_again_is_recorded_once(self):
        self.run_app(
            "def f(x): raise ValueError(x)\nfor i in range(3):\n"
            "    try: f(i)\n"
            "    except ValueError as e: uq_diag.record_exception('demo', '1', e)"
        )
        self.assertEqual(len(self.records()), 1)

    def test_leaving_is_no_crash(self):
        for code in ("sys.exit(3)", "raise KeyboardInterrupt"):
            self.run_app(code)
        self.assertEqual(self.records(), [])

    def test_a_library_crash_is_written_up_at_the_next_start(self):
        r = self.run_app("import signal\nos.kill(os.getpid(), signal.SIGSEGV)")
        self.assertEqual(r.returncode, -11)
        self.assertEqual(self.records(), [])
        self.run_app("")
        (rec,) = self.records()
        self.assertEqual((rec["message"], rec["version"]), ("Segmentation fault", "1.2.3"))
        self.assertIn('File "<string>"', rec["backtrace"])
        self.assertEqual(list(self.crashes.glob(".*")), [])

    def test_a_folder_that_cannot_be_written(self):
        blocked = Path(self.tmp.name) / "file"
        blocked.write_text("")
        r = self.run_app("raise ValueError('x')", XDG_STATE_HOME=str(blocked))
        self.assertIn("[CRASH-005]", r.stderr)
        self.assertEqual(r.returncode, 1)


if __name__ == "__main__":
    unittest.main()
