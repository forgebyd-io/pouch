"""Verify GitHub's candidate, sign-offs, and applicable platform validation."""

from enum import IntEnum
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib


SHA = re.compile(r"[0-9a-f]{40}")
EMAIL_ATOM = rb"[A-Za-z0-9!#$%&'*+/=?^_`{|}~-]+"
DOMAIN_LABEL = rb"[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?"
SIGNER = re.compile(
    rb"[^<>\s](?:[^<>\r\n]*[^<>\s])? <"
    + EMAIL_ATOM + rb"(?:\." + EMAIL_ATOM + rb")*@"
    + DOMAIN_LABEL + rb"(?:\." + DOMAIN_LABEL + rb")*>"
)
PROSE = re.compile(rb"docs/(?:guides|roadmaps)/[A-Za-z0-9_-]+\.md")
PORTABLE_RUST = re.compile(rb"crates/pouch-(?:mock|orm|query)/src/lib\.rs")
PORTABLE_FILES = frozenset(
    ("Cargo.toml", "CHANGELOG.md", "README.md", "benches/.gitkeep", "src/lib.rs")
)
IDENTIFIER = r"[A-Za-z_][A-Za-z0-9_]*"
SCALAR = r"(?:bool|[iu](?:8|16|32|64|128))"
SCALAR_FUNCTION = re.compile(
    rf"(?:pub\s+)?fn\s+{IDENTIFIER}\s*\(([^()]*)\)\s*->\s*{SCALAR}\s*\{{([^{{}}]+)\}}"
)
SCALAR_PARAMETER = re.compile(rf"({IDENTIFIER})\s*:\s*{SCALAR}")
EXPRESSION_TOKEN = re.compile(r"[A-Za-z_][A-Za-z0-9_]*|[0-9]+|[+*/%()<>=&|^ -]+|\s+")
DIFF_MODE = rb"(000000|100644|100755|120000|160000)"
DIFF_HEADER = re.compile(
    rb":" + DIFF_MODE + rb" " + DIFF_MODE + rb" ([0-9a-f]{40}) ([0-9a-f]{40}) ([ADMT])"
)
NULL_OID = b"0" * 40
MAX_TEXT_BYTES = 1024 * 1024


class Scope(IntEnum):
    DOCS = 0
    FULL = 1
    NATIVE_ARM64 = 2


def git(*args: str, accepted_codes: tuple[int, ...] = (0,)) -> bytes:
    result = subprocess.run(
        ["git", "--no-replace-objects", *args], capture_output=True,
    )
    if result.returncode not in accepted_codes:
        raise ValueError(f"git {args[0]} failed (exit {result.returncode})")
    return result.stdout


def verify_candidate(base: str, head: str, candidate: str) -> None:
    if not all(SHA.fullmatch(revision) for revision in (base, head, candidate)):
        raise ValueError("PR revision identifiers must be full commit SHAs")
    if git("rev-parse", "--is-shallow-repository").strip() != b"false":
        raise ValueError("DCO verification requires full Git history")
    actual = git("rev-list", "--parents", "-n", "1", "HEAD").decode("ascii").split()
    if actual != [candidate, base, head]:
        raise ValueError("checkout does not match the event's candidate, base, and head")


def verify_signoffs(base: str, head: str) -> None:
    commits = git("rev-list", f"{base}..{head}").decode("ascii").splitlines()
    if not commits:
        raise ValueError("PR has no incoming commits to attest")
    missing = []
    for commit in commits:
        if not SHA.fullmatch(commit):
            raise ValueError("unexpected commit identifier from Git")
        author, committer, trailers = git(
            "show", "-s", "--no-show-signature", "--no-notes",
            "--format=%an <%ae>%x00%cn <%ce>%x00%(trailers:key=Signed-off-by,valueonly,unfold)",
            commit, "--",
        ).split(b"\0", 2)
        if not any(
            SIGNER.fullmatch(signer) and signer in (author, committer)
            for signer in trailers.splitlines()
        ):
            missing.append(commit)
    if missing:
        raise ValueError("missing valid DCO sign-off on: " + ", ".join(missing))
    print(f"DCO trailers verified for {len(commits)} incoming commits")


def text_blob(revision: str, path: str) -> str | None:
    blob = f"{revision}:{path}"
    if int(git("cat-file", "-s", blob)) > MAX_TEXT_BYTES:
        return None
    try:
        text = git("cat-file", "blob", blob).decode("utf-8")
    except UnicodeDecodeError:
        return None
    if not text.strip() or any(
        not (character.isprintable() or character in "\t\r\n") for character in text
    ):
        return None
    return text


def portable_rust(old: str, new: str) -> bool:
    # With block comments present, a line starting with "//" can contain code
    # after it closes a block. Only remove line comments in unambiguous LF text.
    if any(
        not text.isascii() or "\r" in text or "/*" in text or "*/" in text
        for text in (old, new)
    ):
        return False
    # Changed rustdoc examples also need native validation.
    old_lines, new_lines = (text.splitlines() for text in (old, new))
    old_docs = [line for line in old_lines if line.lstrip().startswith(("//!", "///"))]
    new_docs = [line for line in new_lines if line.lstrip().startswith(("//!", "///"))]
    if old_docs != new_docs:
        return False
    for lines in (old_lines, new_lines):
        code = "\n".join(line for line in lines if not line.lstrip().startswith("//")).strip()
        # Accept only simple functions over fixed-width integer or Boolean values.
        # Layout, pointers, external calls and unfamiliar syntax require native evidence.
        while code:
            function = SCALAR_FUNCTION.match(code)
            if function is None:
                return False
            parameters, expression = function.groups()
            names = {"true", "false"}
            if parameters.strip():
                for parameter in parameters.rstrip().removesuffix(",").split(","):
                    entry = SCALAR_PARAMETER.fullmatch(parameter.strip())
                    if entry is None:
                        return False
                    names.add(entry[1])
            tokens = EXPRESSION_TOKEN.findall(expression)
            if not expression.strip() or "".join(tokens) != expression or any(
                re.fullmatch(IDENTIFIER, token) and token not in names for token in tokens
            ):
                return False
            code = code[function.end():].lstrip()
    return True


def portable_crate(revision: str, crate: str) -> bool:
    # Recheck the leaf at each revision. Later build hooks, dependencies, or
    # extra target sources must not silently inherit an earlier exemption.
    prefix = crate.encode("ascii") + b"/"
    tree = git("ls-tree", "-r", "-z", "--name-only", revision, "--", crate)
    if tree and not tree.endswith(b"\0"):
        raise ValueError("incomplete crate tree from Git")
    allowed = {prefix + name.encode("ascii") for name in PORTABLE_FILES}
    files = set(tree.split(b"\0")[:-1])
    if prefix + b"Cargo.toml" not in files or not files <= allowed:
        return False
    text = text_blob(revision, f"{crate}/Cargo.toml")
    if text is None:
        return False
    try:
        manifest = tomllib.loads(text)
    except tomllib.TOMLDecodeError:
        return False
    package = manifest.get("package")
    return (
        isinstance(package, dict)
        and "links" not in package
        and package.get("build", False) is False
        and not any(
            manifest.get(key)
            for key in (
                "dependencies", "dev-dependencies", "build-dependencies", "features",
                "target", "lib", "bin", "bench", "test", "example",
            )
        )
    )


def file_scope(before: str, after: str, path: bytes) -> Scope:
    prose = PROSE.fullmatch(path)
    rust = PORTABLE_RUST.fullmatch(path)
    if not (prose or rust):
        return Scope.NATIVE_ARM64
    name = path.decode("ascii")
    old, new = (text_blob(revision, name) for revision in (before, after))
    if old is None or new is None:
        return Scope.NATIVE_ARM64
    if prose:
        return Scope.DOCS
    crate = name.removesuffix("/src/lib.rs")
    if portable_rust(old, new) and all(
        portable_crate(revision, crate) for revision in (before, after)
    ):
        return Scope.FULL
    return Scope.NATIVE_ARM64


def diff_scope(before: str, after: str) -> Scope:
    # No path filters or truncation. Renames appear as a deletion plus an addition.
    diff = git(
        "diff", "--raw", "-z", "--no-abbrev", "--no-ext-diff", "--no-textconv", "--no-relative",
        "--ignore-submodules=none", "--no-renames", before, after, "--",
    )
    if not diff:
        return Scope.NATIVE_ARM64
    if not diff.endswith(b"\0"):
        raise ValueError("incomplete NUL-delimited Git diff")
    entries = diff[:-1].split(b"\0")
    if len(entries) % 2:
        raise ValueError("incomplete path in Git diff")
    # Validate every raw record even when one file already requires native ARM64.
    scope = Scope.DOCS
    for header, path in zip(entries[::2], entries[1::2], strict=True):
        record = DIFF_HEADER.fullmatch(header)
        if record is None or not path:
            raise ValueError("invalid Git diff record")
        old_mode, new_mode, old_oid, new_oid, status = record.groups()
        if (
            (old_mode == b"000000") != (status == b"A")
            or (new_mode == b"000000") != (status == b"D")
            or (old_oid == NULL_OID) != (status == b"A")
            or (new_oid == NULL_OID) != (status == b"D")
        ):
            raise ValueError("inconsistent Git diff record")
        if status == b"M" and old_mode == new_mode == b"100644":
            scope = max(scope, file_scope(before, after, path))
        else:
            scope = Scope.NATIVE_ARM64
    return scope


def classify(base: str, head: str, candidate: str) -> Scope:
    # No common ancestor or multiple merge bases cannot establish portability.
    bases = git("merge-base", "--all", base, head, accepted_codes=(0, 1))
    bases = bases.decode("ascii").splitlines()
    if any(not SHA.fullmatch(revision) for revision in bases):
        raise ValueError("unexpected merge base from Git")
    if len(bases) != 1:
        return Scope.NATIVE_ARM64
    return max(diff_scope(bases[0], head), diff_scope(base, candidate))


def main() -> None:
    base, head, candidate = (os.environ[name] for name in ("BASE_SHA", "HEAD_SHA", "GITHUB_SHA"))
    verify_candidate(base, head, candidate)
    print(f"Base: {base}\nHead: {head}\nCandidate: {candidate}")
    verify_signoffs(base, head)
    tier = classify(base, head, candidate)
    if os.environ["BASE_REF"] != "develop":
        tier = Scope.NATIVE_ARM64
    scope = tier.name.lower().replace("_", "-")
    print(f"Validation scope: {scope}")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"platform_scope={scope}\n")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, OSError, ValueError) as error:
        sys.exit(f"PR inspection failed: {error}")
