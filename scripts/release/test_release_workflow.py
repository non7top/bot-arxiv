#!/usr/bin/env python3
"""Contract tests for the GitHub Actions workflows that ship the release.

Properties that break silently and are only observable when a workflow
actually runs: an action reference that is not pinned to a commit SHA, a
``gh`` invocation inside a job that has no checkout for ``gh`` to resolve the
repository from, a release build that stopped binding the lockfile / feature
set / target, a matrix that lost an operating system, and a verification
workflow that quietly gained the ability to publish. The assertions are
text-based on purpose — the helper suites are standard-library only, so no
YAML parser is available; ``scripts/release/validate_workflows.py`` adds a
real YAML parse for local runs.
"""

from __future__ import annotations

import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
WORKFLOW_DIR = ROOT / ".github" / "workflows"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
SHA_PINNED = re.compile(r"^[^@\s]+@[0-9a-f]{40}$")
# Steps are the only 6-space list items that carry a `run:` block; splitting on
# them is enough to attribute a command to the step whose env must declare the
# repository.
STEP_BOUNDARY = re.compile(r"(?m)^      - ")
GH_COMMAND = re.compile(r"(?m)^\s*gh\s+[a-z]")
# The workflows wrap the `-p <package>` part of a build command onto the next
# line with a PowerShell backtick, so the command text is re-joined first.
MATRIX_RUNNER = re.compile(r"(?m)^\s+- runner:\s*(\S+)\s*$")
MATRIX_TARGET = re.compile(r"(?m)^\s+target:\s*(\S+)\s*$")
TAG_TRIGGER = re.compile(r"(?m)^\s+tags:\s*$")
# Workflows that build a downloadable release-shaped artifact: both must keep
# the same lockfile/feature/target contract.
RELEASE_BUILD_WORKFLOWS = ("release.yml", "release-verify.yml")
OS_FAMILIES = ("windows", "ubuntu", "macos")
# OS families switched off in both release workflows for now; empty this tuple
# when they are re-enabled.
VERIFY_DISABLED_FAMILIES = ("windows", "macos")


def target_family(target: str) -> str:
    if "windows" in target:
        return "windows"
    if "apple-darwin" in target:
        return "macos"
    return "ubuntu"


def workflow_files() -> list[Path]:
    return sorted(WORKFLOW_DIR.glob("*.yml"))


def read_workflow(name: str) -> str:
    return (WORKFLOW_DIR / name).read_text(encoding="utf-8")


def cargo_build_commands(text: str) -> list[str]:
    """Join each `cargo build` with its backtick-continued argument lines."""
    lines = text.splitlines()
    commands: list[str] = []
    for index, line in enumerate(lines):
        if "cargo build" not in line:
            continue
        parts = [line.strip()]
        cursor = index
        while parts[-1].endswith("`") and cursor + 1 < len(lines):
            cursor += 1
            parts.append(lines[cursor].strip())
        commands.append(" ".join(parts))
    return commands


class WorkflowContractTests(unittest.TestCase):
    def test_workflow_directory_is_not_empty(self) -> None:
        # Guards the tests below against silently passing over zero files.
        self.assertTrue(workflow_files(), f"no workflow files under {WORKFLOW_DIR}")

    def test_every_action_reference_is_pinned_to_a_commit_sha(self) -> None:
        unpinned: list[str] = []
        for path in workflow_files():
            for number, line in enumerate(
                path.read_text(encoding="utf-8").splitlines(), start=1
            ):
                match = USES.match(line)
                if not match:
                    continue
                reference = match.group(1)
                # A local reusable workflow is versioned by this repository's
                # own commit; only third-party actions need a SHA.
                if reference.startswith("./"):
                    continue
                if not SHA_PINNED.match(reference):
                    unpinned.append(f"{path.name}:{number}: {reference}")
        self.assertEqual(unpinned, [], f"unpinned action references: {unpinned}")

    def test_gh_steps_declare_the_repository_they_act_on(self) -> None:
        """`gh` resolves its repository from a git remote, `GH_REPO`, or
        `--repo`; it never falls back to `GITHUB_REPOSITORY`."""
        release = WORKFLOW_DIR / "release.yml"
        text = release.read_text(encoding="utf-8")
        offenders: list[str] = []
        gh_steps = 0
        for block in STEP_BOUNDARY.split(text):
            if not GH_COMMAND.search(block):
                continue
            gh_steps += 1
            if "GH_REPO:" not in block and "--repo" not in block:
                offenders.append(block.splitlines()[0].strip())
        self.assertGreater(gh_steps, 0, "no gh step found in release.yml")
        self.assertEqual(
            offenders, [], f"gh steps without a repository: {offenders}"
        )

    def test_every_workflow_declares_least_privilege_permissions(self) -> None:
        for path in workflow_files():
            text = path.read_text(encoding="utf-8")
            self.assertIn(
                "permissions:\n  contents: read\n",
                text,
                f"{path.name} must declare top-level `contents: read`",
            )
            self.assertNotIn(
                "pull_request_target",
                text,
                f"{path.name} must not use pull_request_target",
            )
        # The token may be widened only for the publish and apt-repo jobs of
        # release.yml and the release-please job that opens release PRs and tags.
        expected_writers = {"release.yml": 2, "release-please.yml": 1}
        for path in workflow_files():
            widened = path.read_text(encoding="utf-8").count("contents: write")
            expected = expected_writers.get(path.name, 0)
            self.assertEqual(
                widened,
                expected,
                f"{path.name} widens the token in unexpected places",
            )

    def test_release_builds_bind_lockfile_features_and_target(self) -> None:
        for name in RELEASE_BUILD_WORKFLOWS:
            text = read_workflow(name)
            commands = cargo_build_commands(text)
            self.assertTrue(commands, f"{name} has no cargo build step")
            for flags in commands:
                for required in (
                    "--locked",
                    "--release",
                    "--no-default-features",
                    "--target",
                    "-p agent-session-grep-cli",
                ):
                    self.assertIn(
                        required,
                        flags,
                        f"{name}: release build is missing {required}",
                    )

    def test_release_workflows_cover_three_operating_systems(self) -> None:
        expected_targets = {
            "x86_64-pc-windows-msvc",
            "x86_64-unknown-linux-gnu",
            "aarch64-apple-darwin",
        }
        for name in RELEASE_BUILD_WORKFLOWS:
            text = read_workflow(name)
            disabled = VERIFY_DISABLED_FAMILIES
            runners = MATRIX_RUNNER.findall(text)
            for family in OS_FAMILIES:
                if family in disabled:
                    continue
                self.assertTrue(
                    any(family in runner for runner in runners),
                    f"{name}: matrix lost the {family} runner ({runners})",
                )
            wanted_targets = {
                target
                for target in expected_targets
                if target_family(target) not in disabled
            }
            targets = set(MATRIX_TARGET.findall(text))
            self.assertTrue(
                wanted_targets.issubset(targets),
                f"{name}: matrix targets {sorted(targets)} do not cover "
                f"{sorted(wanted_targets)}",
            )
            self.assertIn("fail-fast: false", text, f"{name}: fail-fast is on")
            self.assertIn("timeout-minutes:", text, f"{name}: matrix has no timeout")

    def test_assemble_expects_exactly_the_targets_the_matrix_builds(self) -> None:
        # The assemble job fails unless every promised target has an archive,
        # so its list must follow the build matrix.
        text = read_workflow("release.yml")
        built = set(MATRIX_TARGET.findall(text))
        block = text.split("$expectedTargets = @(", 1)[1].split(")", 1)[0]
        expected = set(re.findall(r"'([^']+)'", block))
        self.assertEqual(expected, built)

    def test_verify_matrix_keeps_one_runner_per_os_family(self) -> None:
        # One runner per OS family keeps verification runner minutes down.
        runners = MATRIX_RUNNER.findall(read_workflow("release-verify.yml"))
        expected = len(OS_FAMILIES) - len(VERIFY_DISABLED_FAMILIES)
        self.assertEqual(len(runners), expected, f"verify runners: {runners}")

    def test_release_workflows_upload_artifacts_with_checksums(self) -> None:
        for name in RELEASE_BUILD_WORKFLOWS:
            text = read_workflow(name)
            self.assertIn("uses: actions/upload-artifact@", text)
            self.assertIn("build-manifest.py checksums", text)
            self.assertIn("--output dist/SHA256SUMS", text)
            self.assertIn("if-no-files-found: error", text)

    def test_release_workflows_gate_builds_on_the_required_ci_workflow(self) -> None:
        for name in RELEASE_BUILD_WORKFLOWS:
            self.assertIn("uses: ./.github/workflows/ci.yml", read_workflow(name))

    def test_verify_workflow_cannot_publish_or_run_on_tags(self) -> None:
        text = read_workflow("release-verify.yml")
        self.assertIn("workflow_dispatch:", text)
        self.assertNotIn("\n    tags:", text)
        self.assertEqual(TAG_TRIGGER.findall(text), [], "verify workflow must not "
                         "trigger on tag pushes")
        self.assertNotIn("gh release", text)
        self.assertNotIn("contents: write", text)
        self.assertNotIn("secrets.", text)

    def test_release_publish_job_never_runs_on_dispatch_and_uses_its_repository(
        self,
    ) -> None:
        text = read_workflow("release.yml")
        self.assertIn("if: github.event_name != 'workflow_dispatch'", text)
        self.assertIn("GH_REPO: ${{ github.repository }}", text)

    def test_release_please_run_starts_the_release_and_empty_tag_skips_it(self) -> None:
        # A tag made with GITHUB_TOKEN does not trigger the tag push, so the
        # release-please run is the trigger; a main push without a tag must
        # skip every job.
        text = read_workflow("release.yml")
        self.assertIn("workflow_run:\n    workflows: [release-please]", text)
        self.assertEqual(text.count("if: needs.tag.outputs.tag != ''"), 2)
        self.assertIn("scripts/release/find-release-tag.sh", text)
        # The reported head_sha is not always the release commit, so the tag
        # job must not depend on it.
        self.assertNotIn("workflow_run.head_sha", text)

    def _find_release_tag(self, tags: list[str], gh_output: str, gh_status: int) -> tuple[int, str]:
        script = ROOT / "scripts" / "release" / "find-release-tag.sh"
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "repo"
            bindir = Path(tmp) / "bin"
            repo.mkdir()
            bindir.mkdir()
            shim = bindir / "gh"
            shim.write_text(f"#!/bin/sh\necho '{gh_output}'\nexit {gh_status}\n")
            shim.chmod(0o755)
            env = {
                "PATH": f"{bindir}:/usr/bin:/bin",
                "HOME": tmp,
                "GIT_CONFIG_GLOBAL": "/dev/null",
                "GIT_CONFIG_SYSTEM": "/dev/null",
            }
            def git(*args: str) -> None:
                subprocess.run(["git", *args], cwd=repo, env=env, check=True, capture_output=True)
            git("init", "-q")
            git("-c", "user.name=t", "-c", "user.email=t@example.invalid",
                "commit", "-q", "--allow-empty", "-m", "c")
            for tag in tags:
                git("tag", tag)
            done = subprocess.run(
                ["bash", str(script)], cwd=repo, env=env, capture_output=True, text=True
            )
            return done.returncode, done.stdout.strip()

    def test_find_release_tag_picks_the_newest_tag_whose_release_has_no_assets(self) -> None:
        tags = ["v0.1.0", "v0.2.0", "v0.10.0", "v1.0.0-rc.1", "not-a-version"]
        self.assertEqual(self._find_release_tag(tags, "0", 0), (0, "v0.10.0"))
        self.assertEqual(self._find_release_tag(tags, "3", 0), (0, ""))
        self.assertEqual(self._find_release_tag([], "0", 0), (0, ""))

    def test_find_release_tag_treats_a_missing_release_as_unpublished_and_fails_on_other_errors(
        self,
    ) -> None:
        self.assertEqual(
            self._find_release_tag(["v0.1.0"], "release not found", 1), (0, "v0.1.0")
        )
        code, out = self._find_release_tag(["v0.1.0"], "HTTP 502", 1)
        self.assertNotEqual(code, 0)
        self.assertEqual(out, "")

    def test_apt_repo_job_publishes_only_stable_releases_after_the_release(self) -> None:
        text = read_workflow("release.yml")
        job = text.split("\n  apt-repo:\n", 1)[1]
        self.assertIn("needs.prepare.outputs.is_stable == 'true'", job)
        self.assertIn("github.event_name != 'workflow_dispatch'", job)
        self.assertIn("needs: [prepare, publish]", job)
        self.assertIn("id-token: write", job)
        self.assertIn("scripts/release/build-deb.sh", job)
        self.assertIn("apt-cosign/.github/actions/publish-apt-repo@", job)
        self.assertIn("apt-cosign/.github/actions/fetch-apt-cosign-sign@", job)

    def test_release_files_are_attested_and_signed_before_upload(self) -> None:
        text = read_workflow("release.yml")
        attest = text.index("actions/attest-build-provenance@")
        sign = text.index("cosign sign-blob")
        upload = text.index("gh release upload")
        self.assertLess(attest, sign)
        self.assertLess(sign, upload)
        self.assertIn("id-token: write", text)
        self.assertIn("attestations: write", text)
        self.assertIn('if [ "$signed" -eq 0 ]', text)


if __name__ == "__main__":
    unittest.main()
