"""Verify GitHub's merge candidate, incoming sign-offs, and validation tier."""

import os
from pathlib import Path
import re
import subprocess
import sys


SHA = re.compile(r"[0-9a-f]{40}")
EMAIL_ATOM = rb"[A-Za-z0-9!#$%&'*+/=?^_`{|}~-]+"
DOMAIN_LABEL = rb"[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?"
SIGNER = re.compile(
    rb"[^<>\s](?:[^<>\r\n]*[^<>\s])? <"
    + EMAIL_ATOM + rb"(?:\." + EMAIL_ATOM + rb")*@"
    + DOMAIN_LABEL + rb"(?:\." + DOMAIN_LABEL + rb")*>"
)
PROSE = re.compile(rb"docs/(?:guides|roadmaps)/[A-Za-z0-9_-]+\.md")
DIFF_MODE = rb"(000000|100644|100755|120000|160000)"
DIFF_HEADER = re.compile(
    rb":" + DIFF_MODE + rb" " + DIFF_MODE + rb" ([0-9a-f]{40}) ([0-9a-f]{40}) ([ADMT])"
)
NULL_OID = b"0" * 40
MAX_PROSE_BYTES = 1024 * 1024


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


def is_prose_blob(revision: str, path: str) -> bool:
    blob = f"{revision}:{path}"
    if int(git("cat-file", "-s", blob)) > MAX_PROSE_BYTES:
        return False
    try:
        text = git("cat-file", "blob", blob).decode("utf-8")
    except UnicodeDecodeError:
        return False
    return bool(text.strip()) and all(
        character.isprintable() or character in "\t\r\n" for character in text
    )


def prose_diff(before: str, after: str) -> bool:
    # No path filters or truncation. Renames appear as a deletion plus an addition.
    diff = git(
        "diff", "--raw", "-z", "--no-abbrev", "--no-ext-diff", "--no-textconv", "--no-relative",
        "--ignore-submodules=none", "--no-renames", before, after, "--",
    )
    if not diff:
        return False
    if not diff.endswith(b"\0"):
        raise ValueError("incomplete NUL-delimited Git diff")
    entries = diff[:-1].split(b"\0")
    if len(entries) % 2:
        raise ValueError("incomplete path in Git diff")
    # Validate every raw record before checking which files qualify.
    paths = []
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
        if status == b"M" and old_mode == new_mode == b"100644" and PROSE.fullmatch(path):
            paths.append(path.decode("ascii"))

    return len(paths) == len(entries) // 2 and all(
        is_prose_blob(before, path) and is_prose_blob(after, path) for path in paths
    )


def classify(base: str, head: str, candidate: str) -> str:
    # No common ancestor or multiple merge bases cannot establish lightweight scope.
    bases = git("merge-base", "--all", base, head, accepted_codes=(0, 1))
    bases = bases.decode("ascii").splitlines()
    if any(not SHA.fullmatch(revision) for revision in bases):
        raise ValueError("unexpected merge base from Git")
    if len(bases) != 1:
        return "full"
    incoming_prose = prose_diff(bases[0], head)
    candidate_prose = prose_diff(base, candidate)
    if incoming_prose and candidate_prose:
        return "docs"
    return "full"


def main() -> None:
    base, head, candidate = (os.environ[name] for name in ("BASE_SHA", "HEAD_SHA", "GITHUB_SHA"))
    verify_candidate(base, head, candidate)
    print(f"Base: {base}\nHead: {head}\nCandidate: {candidate}")
    verify_signoffs(base, head)
    scope = classify(base, head, candidate)
    print(f"Validation scope: {scope}")
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"scope={scope}\n")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, OSError, ValueError) as error:
        sys.exit(f"PR inspection failed: {error}")
