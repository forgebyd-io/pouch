"""Test PR inspection against disposable, local Git repositories."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).with_name("inspect-pr.py").resolve()
OVERLAPPING_COMMENTS = """pub fn alignment() -> u32 {
    /*
    // */ core::mem::align_of::<usize>() as u32 /*
    */
}
"""


class InspectPullRequest(unittest.TestCase):
    def test_temporary_stable_gate_negative_control(self):
        self.fail("intentional POUCH-00018 stable CI negative control")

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
        self.portable = self.repo / "crates/pouch-query/src/lib.rs"
        self.portable.parent.mkdir(parents=True)
        self.portable.write_text("pub fn literal() -> u32 { 1 }\n", encoding="utf-8")
        self.manifest = self.portable.parents[1] / "Cargo.toml"
        self.manifest.write_text(
            '[package]\nname = "pouch-query"\nversion = "0.1.0"\n', encoding="utf-8",
        )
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

    def inspect(self, *, wrong_head=False, shallow=False, git_failure=None, base_ref="develop"):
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
        output = self.root / f"output-{head}"
        result = subprocess.run(
            [sys.executable, str(SCRIPT)], cwd=checkout, capture_output=True, text=True,
            env={
                **self.env,
                **git_env,
                "BASE_REF": base_ref,
                "BASE_SHA": self.base,
                "HEAD_SHA": self.base if wrong_head else head,
                "GITHUB_SHA": candidate,
                "GITHUB_OUTPUT": str(output),
            },
        )
        return result, output

    def assert_scope(self, expected, **options):
        result, output = self.inspect(**options)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(output.read_text(encoding="utf-8"), f"platform_scope={expected}\n")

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

    def test_portable_rust_edit(self):
        self.portable.write_text(
            "pub fn literal(value: u32) -> u32 { (value + 2) * 3 }\n",
            encoding="utf-8",
        )
        self.edit_prose()
        self.commit("-sm", "edit portable function and guide")
        self.assert_scope("full")

    def test_sensitive_rust_in_portable_path(self):
        examples = (
            "pub unsafe fn literal() -> u32 { 1 }",
            'extern "C" { fn sqlite3_close(); }',
            '#[cfg(target_arch = "aarch64")] pub struct Data;',
            "#[repr(align(16))] pub struct Data;",
            "use core :: sync :: atomic :: AtomicU32;",
            "use std :: fs :: File;",
            "pub fn pointer() -> *const u32 { loop {} }",
            "pub fn on_boundary(x: &u8) -> bool { (&raw const *x).addr() & 7 == 0 }",
            "pub struct Data { pub small: u8, pub large: u64 }",
            OVERLAPPING_COMMENTS,
            "/// ```\n/// use std::fs::File;\n/// ```\npub fn literal() -> u32 { 1 }",
        )
        for source in examples:
            with self.subTest(source=source):
                self.git("switch", "-C", "head", self.base)
                self.git("branch", "-f", "base", self.base)
                self.portable.write_text(source + "\n", encoding="utf-8")
                self.commit("-sm", "edit platform-sensitive source")
                self.assert_scope("native-arm64")

    def test_platform_sensitive_paths(self):
        for path in (
            "crates/pouch-sqlite/src/lib.rs",
            "crates/pouch-pgsql/src/lib.rs",
            "crates/pouch-mysql/src/lib.rs",
            "crates/pouch-query/Cargo.toml",
            "xtask/src/commands/check.rs",
            ".docker/compose.yml",
        ):
            with self.subTest(path=path):
                self.git("switch", "-C", "head", self.base)
                existing = self.repo / path
                existing.parent.mkdir(parents=True, exist_ok=True)
                existing.write_text("baseline\n", encoding="utf-8")
                self.commit("-sm", "add baseline file")
                self.git("branch", "-f", "base", "HEAD")
                original_base = self.base
                self.base = self.git("rev-parse", "HEAD")
                existing.write_text("revised\n", encoding="utf-8")
                self.commit("-sm", "edit platform-sensitive path")
                self.assert_scope("native-arm64")
                self.base = original_base

    def test_removed_sensitive_rust(self):
        self.portable.write_text("#[repr(align(16))] pub struct Data;\n", encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "--amend", "-sm", "base with alignment")
        self.base = self.git("rev-parse", "HEAD")
        self.git("branch", "-f", "base", self.base)
        self.portable.write_text("pub struct Data;\n", encoding="utf-8")
        self.commit("-sm", "remove alignment")
        self.assert_scope("native-arm64")

    def test_prior_dependency_disables_portable_path(self):
        with self.manifest.open("a", encoding="utf-8") as manifest:
            manifest.write('[dependencies]\nlibc = "0.2"\n')
        self.git("add", "-A")
        self.git("commit", "--amend", "-sm", "base with native dependency")
        self.base = self.git("rev-parse", "HEAD")
        self.git("branch", "-f", "base", self.base)
        self.portable.write_text("pub fn literal() -> u32 { 2 }\n", encoding="utf-8")
        self.commit("-sm", "edit library with native dependency")
        self.assert_scope("native-arm64")

    def test_removal_of_unrecognized_portable_syntax(self):
        self.portable.write_text(
            "pub fn on_boundary(x: &u8) -> bool { (&raw const *x).addr() & 7 == 0 }\n",
            encoding="utf-8",
        )
        self.git("add", "-A")
        self.git("commit", "--amend", "-sm", "base with raw borrow")
        self.base = self.git("rev-parse", "HEAD")
        self.git("branch", "-f", "base", self.base)
        self.portable.write_text("pub fn literal() -> u32 { 2 }\n", encoding="utf-8")
        self.commit("-sm", "remove raw borrow")
        self.assert_scope("native-arm64")

    def test_removal_of_overlapping_comments(self):
        self.portable.write_text(OVERLAPPING_COMMENTS, encoding="utf-8")
        self.git("add", "-A")
        self.git("commit", "--amend", "-sm", "base with architecture-specific alignment")
        self.base = self.git("rev-parse", "HEAD")
        self.git("branch", "-f", "base", self.base)
        self.portable.write_text("pub fn literal() -> u32 { 2 }\n", encoding="utf-8")
        self.commit("-sm", "replace architecture-specific alignment")
        self.assert_scope("native-arm64")

    def test_stable_route_forces_native(self):
        self.edit_prose()
        self.commit("-sm", "edit guide")
        self.assert_scope("native-arm64", base_ref="main")

    def test_mixed_change(self):
        self.edit_prose()
        (self.repo / "code.rs").write_text("fn main() {}", encoding="utf-8")
        self.commit("-sm", "edit guide and code")
        self.assert_scope("native-arm64")

    def test_workflow_change(self):
        self.edit_prose()
        workflow = self.repo / ".github/workflows/ci.yml"
        workflow.parent.mkdir(parents=True)
        workflow.write_text("name: test\n", encoding="utf-8")
        self.commit("-sm", "edit workflow")
        self.assert_scope("native-arm64")

    def test_script_change(self):
        self.edit_prose()
        script = self.repo / ".github/scripts/inspect-pr.py"
        script.parent.mkdir(parents=True)
        script.write_text("pass\n", encoding="utf-8")
        self.commit("-sm", "edit script")
        self.assert_scope("native-arm64")

    def test_untrusted_filename(self):
        self.edit_prose()
        unusual = self.prose.parent / "name\nscope=docs.md"
        unusual.write_text("# Added\n", encoding="utf-8")
        self.commit("-sm", "add a filename with a newline")
        self.assert_scope("native-arm64")

    def test_gitlink_with_ignored_submodule_setting(self):
        self.edit_prose()
        self.git("add", str(self.prose))
        self.git("config", "diff.ignoreSubmodules", "all")
        self.git("update-index", "--add", "--cacheinfo", f"160000,{self.base},plugin")
        self.git("commit", "-sm", "edit guide and add gitlink")
        self.assert_scope("native-arm64")

    def test_rename(self):
        self.prose.rename(self.prose.with_name("renamed.md"))
        self.commit("-sm", "rename guide")
        self.assert_scope("native-arm64")

    def test_deletion(self):
        self.prose.unlink()
        self.commit("-sm", "delete guide")
        self.assert_scope("native-arm64")

    def test_binary(self):
        self.edit_prose(b"# Heading\0\n")
        self.commit("-sm", "binary blob")
        self.assert_scope("native-arm64")

    def test_invalid_text(self):
        self.edit_prose(b"# Heading\xff\n")
        self.commit("-sm", "invalid text")
        self.assert_scope("native-arm64")

    def test_symlink(self):
        self.prose.unlink()
        self.prose.symlink_to("missing")
        self.commit("-sm", "symlink")
        self.assert_scope("native-arm64")

    def test_empty_diff(self):
        self.edit_prose()
        self.commit("-sm", "change")
        self.git("revert", "--no-edit", "--signoff", "HEAD")
        self.assert_scope("native-arm64")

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
