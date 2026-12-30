"""Test PR inspection against disposable, local Git repositories."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("inspect-pr.py").resolve()


class InspectPullRequest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.env = {
            **os.environ,
            "GIT_CONFIG_GLOBAL": os.devnull,
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_AUTHOR_NAME": "Pouch Fixture",
            "GIT_AUTHOR_EMAIL": "fixture@example.com",
            "GIT_COMMITTER_NAME": "Pouch Fixture",
            "GIT_COMMITTER_EMAIL": "fixture@example.com",
        }
        self.git("init", "--initial-branch=base")
        self.prose = self.repo / "docs/guides/example.md"
        self.prose.parent.mkdir(parents=True)
        self.prose.write_text("# Original\n", encoding="utf-8")
        self.git("add", ".")
        self.git("commit", "-sm", "base")
        self.base = self.git("rev-parse", "HEAD")
        self.git("switch", "-c", "head")

    def git(self, *args, env=None):
        return subprocess.run(
            ["git", *args], cwd=self.repo, env=env or self.env,
            check=True, capture_output=True, text=True,
        ).stdout.strip()

    def commit(self, *args, env=None):
        self.git("add", "-A")
        self.git("commit", *args, env=env)

    def inspect(self, *, wrong_head=False, shallow=False, git_failure=None):
        head = self.git("rev-parse", "HEAD")
        self.git("switch", "base")
        self.git("merge", "--no-ff", "--no-edit", head)
        candidate = self.git("rev-parse", "HEAD")
        checkout = self.repo
        if shallow:
            checkout = self.root / "shallow"
            self.git("clone", "--depth=1", self.repo.as_uri(), str(checkout))
        git_env = {}
        if git_failure:
            # Fail after candidate and DCO validation but before a scope is emitted.
            wrapper = self.root / "git"
            wrapper.write_text(
                '#!/bin/sh\nif [ "$2" = diff ]; then ' + git_failure
                + '; fi\nexec "$REAL_GIT" "$@"\n',
                encoding="utf-8",
            )
            wrapper.chmod(0o700)
            git_env = {
                "PATH": f"{self.root}{os.pathsep}{self.env['PATH']}",
                "REAL_GIT": shutil.which("git"),
            }
        output = self.root / "output"
        result = subprocess.run(
            [sys.executable, str(SCRIPT)], cwd=checkout, capture_output=True, text=True,
            env={
                **self.env,
                **git_env,
                "BASE_SHA": self.base,
                "HEAD_SHA": self.base if wrong_head else head,
                "GITHUB_SHA": candidate,
                "GITHUB_OUTPUT": str(output),
            },
        )
        return result, output

    def assert_scope(self, expected):
        result, output = self.inspect()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output.read_text(encoding="utf-8"), f"scope={expected}\n")

    def assert_rejected(self, diagnostic, **options):
        result, output = self.inspect(**options)
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn(diagnostic, result.stderr)
        self.assertFalse(output.exists())

    def edit_prose(self, content=b"# Revised guide\n"):
        self.prose.write_bytes(content)

    def test_regular_prose_only(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_scope("docs")

    def test_mixed_change(self):
        self.edit_prose()
        (self.repo / "code.rs").write_text("fn main() {}", encoding="utf-8")
        self.commit("-sm", "edit guide and code")
        self.assert_scope("full")

    def test_workflow_change(self):
        self.edit_prose()
        workflow = self.repo / ".github/workflows/ci.yml"
        workflow.parent.mkdir(parents=True)
        workflow.write_text("name: test\n", encoding="utf-8")
        self.commit("-sm", "edit workflow")
        self.assert_scope("full")

    def test_script_change(self):
        self.edit_prose()
        script = self.repo / ".github/scripts/inspect-pr.py"
        script.parent.mkdir(parents=True)
        script.write_text("pass\n", encoding="utf-8")
        self.commit("-sm", "edit script")
        self.assert_scope("full")

    def test_untrusted_filename(self):
        self.edit_prose()
        unusual = self.prose.parent / "name\nscope=docs.md"
        unusual.write_text("# Added\n", encoding="utf-8")
        self.commit("-sm", "add a filename with a newline")
        self.assert_scope("full")

    def test_gitlink_with_ignored_submodule_setting(self):
        self.edit_prose()
        self.git("add", str(self.prose))
        self.git("config", "diff.ignoreSubmodules", "all")
        self.git("update-index", "--add", "--cacheinfo", f"160000,{self.base},plugin")
        self.git("commit", "-sm", "edit guide and add gitlink")
        self.assert_scope("full")

    def test_rename(self):
        self.prose.rename(self.prose.with_name("renamed.md"))
        self.commit("-sm", "rename guide")
        self.assert_scope("full")

    def test_deletion(self):
        self.prose.unlink()
        self.commit("-sm", "delete guide")
        self.assert_scope("full")

    def test_binary(self):
        self.edit_prose(b"# Heading\0\n")
        self.commit("-sm", "binary blob")
        self.assert_scope("full")

    def test_invalid_text(self):
        self.edit_prose(b"# Heading\xff\n")
        self.commit("-sm", "invalid text")
        self.assert_scope("full")

    def test_symlink(self):
        self.prose.unlink()
        self.prose.symlink_to("missing")
        self.commit("-sm", "symlink")
        self.assert_scope("full")

    def test_empty_diff(self):
        self.edit_prose()
        self.commit("-sm", "change")
        self.git("revert", "--no-edit", "--signoff", "HEAD")
        self.assert_scope("full")

    def test_all_incoming_commits_require_signoff(self):
        self.edit_prose()
        self.commit("-m", "unsigned")
        self.edit_prose(b"# A second edit\n")
        self.commit("-sm", "signed")
        self.assert_rejected("missing valid DCO sign-off")

    def test_malformed_trailer(self):
        self.edit_prose()
        self.commit("-m", "malformed", "-m", "Signed-off-by: Pouch Fixture")
        self.assert_rejected("missing valid DCO sign-off")

    def test_wrong_signer(self):
        self.edit_prose()
        self.commit("-m", "mismatch", "-m", "Signed-off-by: Someone <other@example.com>")
        self.assert_rejected("missing valid DCO sign-off")

    def test_matching_malformed_identity(self):
        self.edit_prose()
        self.commit("-sm", "bad identity", env={
            **self.env,
            "GIT_AUTHOR_EMAIL": "fixture@@example.com",
            "GIT_COMMITTER_EMAIL": "fixture@@example.com",
        })
        self.assert_rejected("missing valid DCO sign-off")

    def test_noreply_identity(self):
        self.edit_prose()
        self.commit("-sm", "noreply", env={
            **self.env,
            "GIT_AUTHOR_EMAIL": "123+fixture@users.noreply.github.com",
            "GIT_COMMITTER_EMAIL": "123+fixture@users.noreply.github.com",
        })
        self.assert_scope("docs")

    def test_wrong_candidate_parents(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected("does not match", wrong_head=True)

    def test_shallow_history(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected("requires full Git history", shallow=True)

    def test_git_diff_error_fails_closed(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected("git diff failed", git_failure="exit 128")

    def test_incomplete_git_diff_fails_closed(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected("incomplete NUL-delimited Git diff",
                             git_failure="printf 'incomplete'; exit 0")

    def test_malformed_git_diff_header_fails_closed(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected(
            "invalid Git diff record",
            git_failure=(
                "printf '%s\\000%s\\000' ':100644 100644 garbage M' "
                "'docs/guides/example.md'; exit 0"
            ),
        )

    def test_empty_git_diff_path_fails_closed(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_rejected(
            "invalid Git diff record",
            git_failure=(
                "printf '%s\\000%s\\000' "
                f"':100644 100644 {self.base} {self.base} M' ''; exit 0"
            ),
        )


if __name__ == "__main__":
    unittest.main()
