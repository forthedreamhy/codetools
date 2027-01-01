"""Offline release regression tests. Run with Python 3.11+ and PyYAML.

    python3 tests/test_release.py -v

Execute the actual publish steps with a fake gh and a fresh dist per job.
The graph checks enforce mutual exclusion; the behavioral checks exercise
both possible orders without relying on sleeps or a live Actions runner.
"""

import hashlib
import io
import json
import os
import subprocess
import tempfile
import unittest
from contextlib import chdir, redirect_stdout
from fnmatch import fnmatchcase
from pathlib import Path
from unittest.mock import patch

import yaml


WORKFLOW = Path(__file__).resolve().parents[1] / ".github/workflows/release.yml"
FLOW = yaml.safe_load(WORKFLOW.read_text())
JOBS = FLOW["jobs"]
TAG = "v1.2.3-rc.1"
REPO = "offline/codetools"
MANIFEST = "checksums.txt"
CORE = {"codetools.exe": b"windows", f"codetools-{TAG}-linux-x86_64.tar.gz": b"linux"}
MAC = {f"codetools-{TAG}-macos-aarch64.tar.gz": b"mac"}
FILES = {"publish-core": CORE, "publish-macos": MAC}


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.remote = {}
        self.uploads = []
        self.failure = None

    def test_independent_builds_and_tag_scoped_writers(self):
        tag = "${{ github.event.release.tag_name || inputs.tag }}"
        self.assertEqual(FLOW["env"]["RELEASE_TAG"], tag)
        self.assertEqual(FLOW["permissions"], {"contents": "read"})
        self.assertNotIn("concurrency", FLOW)
        for platform in ("core", "macos"):
            build = JOBS["build-" + platform]
            self.assertNotIn("needs", build)
            self.assertNotIn("concurrency", build)
            self.assertEqual(build.get("permissions", FLOW["permissions"]), {"contents": "read"})
            self.assertNotIn("checksums.txt", str(build))
            publisher = JOBS["publish-" + platform]
            self.assertEqual(publisher["needs"], "build-" + platform)
            self.assertEqual(publisher["concurrency"], {
                "group": "release-assets-" + tag,
                "cancel-in-progress": False,
                "queue": "max",
            })
            self.assertEqual(publisher["permissions"], {"contents": "write"})

    def test_artifact_selection_is_disjoint(self):
        artifacts = {}
        for platform in ("core", "macos"):
            job = JOBS["build-" + platform]
            upload, = [s for s in job["steps"] if s.get("uses", "").startswith("actions/upload-artifact@")]
            matrix = job.get("strategy", {}).get("matrix", {}).get("include", [{}])
            for entry in matrix:
                name = upload["with"]["name"].replace("${{ matrix.target_label }}", entry.get("target_label", ""))
                self.assertNotIn(name, artifacts)
                artifacts[name] = "publish-" + platform
        self.assertEqual(len(artifacts), 3)
        for job in FILES:
            step, = [s for s in JOBS[job]["steps"] if s.get("uses", "").startswith("actions/download-artifact@")]
            args = step["with"]
            self.assertEqual(args["path"], "dist")
            selected = {n for n in artifacts if fnmatchcase(n, args.get("name", args.get("pattern", "*")))}
            self.assertEqual(selected, {n for n in artifacts if artifacts[n] == job})
            if len(selected) > 1:
                self.assertTrue(args["merge-multiple"])

    def gh(self, command, *, text):
        self.assertTrue(text)
        op, args = command[2], command[6:]
        self.assertEqual(command[:6], ["gh", "release", op, TAG, "--repo", REPO])
        if op == self.failure:
            raise subprocess.CalledProcessError(1, command)
        if op == "view":
            self.assertEqual(args, ["--json", "assets"])
            return json.dumps({"assets": [{"name": n} for n in self.remote]})
        if op == "download":
            self.assertEqual(args, ["-p", args[1]])
            Path(args[1]).write_bytes(self.remote[args[1]])
        elif op == "upload":
            self.assertEqual(args[-1], "--clobber")
            self.uploads.append(set(args[:-1]))
            for name in args[:-1]:
                # gh --clobber can delete the old file before an upload fails.
                self.remote.pop(name, None)
                if self.failure == name:
                    raise subprocess.CalledProcessError(1, command)
                self.remote[name] = Path(name).read_bytes()
        else:
            self.fail(f"Unexpected gh command: {command}")
        return ""

    def publish(self, job, files=None):
        step, = [s for s in JOBS[job]["steps"] if "run" in s]
        self.assertEqual(step["shell"], "python")
        self.assertEqual(step["working-directory"], "dist")
        env = dict(GITHUB_JOB=job, RELEASE_TAG=TAG, GITHUB_REPOSITORY=REPO, PATH="")
        files = FILES[job] if files is None else files
        with tempfile.TemporaryDirectory() as d, chdir(d):
            for name, data in files.items():
                Path(name).write_bytes(data)
            with (
                patch.dict(os.environ, env, clear=True),
                patch.object(subprocess, "check_output", self.gh),
                redirect_stdout(io.StringIO()),
            ):
                exec(compile(step["run"], str(WORKFLOW), "exec"), {})
        self.assertEqual(self.uploads[-2:], [set(files), {MANIFEST}])

    def check_release(self, expected):
        self.assertEqual({k: v for k, v in self.remote.items() if k != MANIFEST}, expected)
        lines = [f"{hashlib.sha256(data).hexdigest()}  {name}" for name, data in expected.items()]
        self.assertCountEqual(self.remote[MANIFEST].decode().splitlines(), lines)

    def test_core_alone_then_macos(self):
        self.publish("publish-core")
        self.check_release(CORE)
        self.publish("publish-macos")
        self.check_release(CORE | MAC)

    def test_macos_alone_then_core(self):
        self.publish("publish-macos")
        self.check_release(MAC)
        self.publish("publish-core")
        self.check_release(CORE | MAC)

    def test_reruns_replace_exact_names_and_preserve_other_entries(self):
        extra = {"extra file.zip": b"extra"}
        self.remote.update(extra)
        self.remote[MANIFEST] = (
            f"{hashlib.sha256(b'extra').hexdigest()}  extra file.zip\n"
            + (f"{'0' * 64}  codetools.exe\n" * 2)
        ).encode()
        self.publish("publish-core")
        self.publish("publish-macos")
        expected = CORE | MAC | extra
        self.check_release(expected)
        for job, files in FILES.items():
            changed = {name: data + b"-rebuilt" for name, data in files.items()}
            self.publish(job, changed)
            expected.update(changed)
            self.check_release(expected)
            before = self.remote.copy()
            self.publish(job, changed)
            self.assertEqual(self.remote, before)

    def test_recover_missing_manifest_or_peer_line(self):
        self.remote.update(CORE)
        self.publish("publish-macos")
        self.check_release(CORE | MAC)
        self.remote[MANIFEST] = b""
        self.publish("publish-core")
        self.check_release(CORE | MAC)

    def test_read_errors_never_overwrite(self):
        self.publish("publish-macos")
        before = self.remote.copy()
        self.uploads.clear()
        for failure in ("view", "download"):
            self.failure = failure
            with self.assertRaises(subprocess.CalledProcessError):
                self.publish("publish-core")
            self.assertEqual(self.remote, before)
            self.assertEqual(self.uploads, [])

    def test_bad_manifest_or_missing_local_asset_stops_before_upload(self):
        self.remote[MANIFEST] = b"not a checksum\n"
        with self.assertRaises(ValueError):
            self.publish("publish-macos")
        self.remote.clear()
        with self.assertRaises(FileNotFoundError):
            self.publish("publish-core", {"codetools.exe": b"windows"})
        self.assertEqual(self.uploads, [])

    def test_retry_after_manifest_upload_interruption(self):
        self.publish("publish-core")
        self.failure = MANIFEST
        with self.assertRaises(subprocess.CalledProcessError):
            self.publish("publish-macos")
        self.assertNotIn(MANIFEST, self.remote)
        self.failure = None
        self.publish("publish-macos")
        self.check_release(CORE | MAC)

    def test_binary_upload_failure_does_not_publish_manifest(self):
        self.publish("publish-core")
        before = self.remote.copy()
        self.failure = next(iter(MAC))
        with self.assertRaises(subprocess.CalledProcessError):
            self.publish("publish-macos")
        self.assertEqual(self.remote, before)
        self.assertEqual(self.uploads[-1], set(MAC))


if __name__ == "__main__":
    unittest.main()
