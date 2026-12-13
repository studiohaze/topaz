"""Adapter behavior checks using temporary inputs and mocked network boundaries.

The miniature build copies a Python source to its product path. It exercises
clean/edit orchestration and observable output without substituting for a
language compiler or producing benchmark measurements.
"""

import contextlib
import io
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bench


class AdapterTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.suite = self.root / "suite"
        self.program = self.suite / "programs" / "probe"
        self.program.mkdir(parents=True)
        self.original = b'print("bench-v1:checked")\n'
        (self.program / "main.py").write_bytes(self.original)
        (self.program / "expected.txt").write_bytes(b"bench-v1:checked\n")
        (self.program / "input.json").write_bytes(b"[]\n")
        self.work = self.root / "work"
        self.logs = self.root / "logs"
        self.cache = self.root / "cache"
        for directory in (self.work, self.logs, self.cache):
            directory.mkdir()
        root_patch = patch.object(bench, "ROOT", self.suite)
        root_patch.start()
        self.addCleanup(root_patch.stop)
        self.case = {
            "id": "probe-python", "program": "probe", "language": "python",
            "mode": "interpreted", "build": True,
        }
        self.env = bench.base_environment({})

    def fixture_commands(self, case, directory, tools, releases):
        copy = "import shutil; shutil.copyfile('main.py', 'product/program.py')"
        return [sys.executable, "-c", copy], [sys.executable, str(directory / "product/program.py")]

    def run_job(self, metric, state, *, iteration=0):
        job = {"case_id": self.case["id"], "metric": metric,
               "iteration": iteration, "warmup": False}
        return bench.run_job(job, self.case, state, self.work, self.env,
                             {}, {}, self.logs, 10, "smoke", 0)

    def archive(self, path, files=None, link=None):
        with tarfile.open(path, "w:gz") as bundle:
            for name, payload in (files or {}).items():
                member = tarfile.TarInfo(name)
                member.size = len(payload)
                member.mode = 0o644
                bundle.addfile(member, io.BytesIO(payload))
            if link is not None:
                member = tarfile.TarInfo("source/link")
                member.type = link
                member.linkname = "../escaped"
                bundle.addfile(member)

    def test_clean_then_edit_changes_real_output_without_collecting_metrics(self):
        state = {}
        with patch.object(bench, "commands", side_effect=self.fixture_commands), \
                patch.object(bench, "measure", side_effect=AssertionError("quick mode must not measure")):
            clean = self.run_job("build_clean", state)
            edited = self.run_job("build_edit", state)
        for sample in (clean, edited):
            self.assertIsNone(sample["elapsed_ns"])
            self.assertIsNone(sample["peak_rss_bytes"])

    def test_failed_clean_build_invalidates_a_previous_success_and_blocks_edit(self):
        state = {"clean_iteration": 0}
        with patch.object(bench, "commands", side_effect=self.fixture_commands), \
                patch.object(bench, "command", side_effect=bench.SetupError("build failed")):
            with self.assertRaises(bench.SetupError):
                self.run_job("build_clean", state)
        with patch.object(bench, "command") as launch, patch.object(bench, "measure") as measure:
            self.run_job("build_edit", state)
        launch.assert_not_called()
        measure.assert_not_called()

    def test_incorrect_clean_output_cannot_authorize_edit(self):
        state = {}
        with patch.object(bench, "commands", side_effect=self.fixture_commands), \
                patch.object(bench, "command", side_effect=[b"", b"wrong\n"]):
            self.run_job("build_clean", state)
        with patch.object(bench, "command") as launch:
            self.run_job("build_edit", state)
        launch.assert_not_called()

    def test_edit_requires_the_same_clean_iteration(self):
        directory = bench.write_workspace(self.case, self.work)
        state = {"directory": directory, "clean_iteration": 0}
        with patch.object(bench, "command") as launch:
            self.run_job("build_edit", state, iteration=1)
        launch.assert_not_called()

    def test_windows_topaz_run_does_not_substitute_root_memory_for_workers(self):
        (self.program / "main.tpz").write_text('import std.io\nio.writeLine("bench-v1:checked")\n', encoding="utf-8")
        case = {**self.case, "id": "probe-topaz", "language": "topaz", "mode": "run", "build": False}
        directory = bench.write_workspace(case, self.work)
        state = {"directory": directory, "run": ["topaz", "run", "main.tpz"],
                 "build": None, "env": self.env}
        job = {"case_id": case["id"], "metric": "runtime", "iteration": 0, "warmup": False}
        observation = {"elapsed_ns": None, "peak_rss_bytes": None,
                       "memory_scope": "not-measured", "timed_out": False,
                       "exit_code": 0, "stdout": b"bench-v1:checked\n", "stderr": b""}
        with patch.object(bench, "os", SimpleNamespace(name="nt")), \
                patch.object(bench, "measure", return_value=observation) as measure:
            sample = bench.run_job(job, case, state, self.work, self.env,
                                   {}, {}, self.logs, 10, "benchmark", 0)
        self.assertFalse(measure.call_args.kwargs["memory"])
        self.assertIsNone(sample["peak_rss_bytes"])
        self.assertTrue(sample["memory_reason"])

    def test_baseline_times_execution_without_collecting_memory(self):
        directory = bench.write_workspace(self.case, self.work)
        state = {"directory": directory, "build": None, "env": self.env,
                 "run": [sys.executable, str(directory / "main.py")]}
        job = {"case_id": self.case["id"], "metric": "runtime", "iteration": 0, "warmup": False}
        observation = {"elapsed_ns": 1000, "peak_rss_bytes": None,
                       "memory_scope": "not-measured", "timed_out": False,
                       "exit_code": 0, "stdout": b"bench-v1:checked\n", "stderr": b""}
        with patch.object(bench, "measure", return_value=observation) as measure:
            sample = bench.run_job(job, self.case, state, self.work, self.env,
                                   {}, {}, self.logs, 10, "baseline", 0)
        self.assertFalse(measure.call_args.kwargs["memory"])
        self.assertEqual(sample["elapsed_ns"], 1000)
        self.assertIsNone(sample["peak_rss_bytes"])

    def test_core_kit_is_rejected_before_acquisition(self):
        with patch.object(bench, "read_url") as network:
            with self.assertRaises(bench.SetupError):
                bench.acquire_release("5.21.0", {"channel": "core-kit"}, self.cache,
                                      self.work, self.env, self.logs, "benchmark", 10)
        network.assert_not_called()

    def test_source_archive_rejects_traversal_and_links(self):
        for index, member in enumerate(("../escaped", "source/../../escaped", "/absolute", "C:/escape")):
            with self.subTest(member=member):
                archive = self.root / "unsafe.tar.gz"
                self.archive(archive, {member: b"outside"})
                with self.assertRaises(bench.SetupError):
                    bench.extract_source(archive, self.root / f"extract-path-{index}")
        for index, kind in enumerate((tarfile.SYMTYPE, tarfile.LNKTYPE)):
            with self.subTest(link=kind):
                archive = self.root / "link.tar.gz"
                self.archive(archive, link=kind)
                with self.assertRaises(bench.SetupError):
                    bench.extract_source(archive, self.root / f"extract-link-{index}")
        self.assertFalse((self.root / "escaped").exists())

    def test_quick_and_duplicate_argument_validation(self):
        rejected = [
            ["--languages", "python,python"],
            ["--programs", "sieve,sieve"],
            ["--quick"],
            ["--quick", "--releases", "5.21.0,5.21.1"],
            ["--quick", "--releases", "5.21.0", "--programs", "sieve,matrix"],
            ["--baseline", "--quick", "--releases", "5.21.0", "--programs", "fibonacci"],
        ]
        for argv in rejected:
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()):
                with self.assertRaises(SystemExit) as error:
                    bench.parse_args(argv)
                self.assertEqual(error.exception.code, 2)
        with patch.object(bench, "read_url") as network:
            with self.assertRaises(bench.SetupError):
                bench.official_releases("5.21.0,5.21.0")
        network.assert_not_called()
        quick = bench.parse_args(["--quick", "--releases", "5.21.0", "--languages", "python"])
        self.assertEqual((quick.repetitions, quick.warmups), (1, 0))
        baseline = bench.parse_args(["--baseline", "--releases", "5.21.3"])
        self.assertEqual((baseline.repetitions, baseline.warmups), (15, 3))

    @unittest.skipUnless(shutil.which("node"), "Node is required for the CommonJS boundary check")
    def test_commonjs_product_runs_beneath_an_es_module_parent(self):
        (self.root / "package.json").write_text('{"type":"module"}\n', encoding="utf-8")
        (self.program / "main.ts").write_text('console.log("checked");\n', encoding="utf-8")
        case = {**self.case, "id": "probe-typescript", "language": "typescript"}
        directory = bench.write_workspace(case, self.work)
        product = directory / "product" / "main.js"
        product.write_text('require("node:fs"); process.stdout.write("checked\\n");\n', encoding="utf-8")
        result = subprocess.run([shutil.which("node"), str(product)], cwd=directory,
                                capture_output=True, timeout=10, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))


if __name__ == "__main__":
    unittest.main()
