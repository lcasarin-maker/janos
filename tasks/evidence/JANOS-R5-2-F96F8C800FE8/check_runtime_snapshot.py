"""Check the local wrappers and the recorded runtime declaration graph offline."""

import hashlib
import json
import re
from collections import Counter
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def git_blob_id(data):
    return hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()


def is_sha(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{40}", value)


folder = Path(__file__).resolve().parent
repo = folder.parents[2]
audit = json.loads((folder / "runtime-audit.json").read_text(encoding="utf-8"))
common = audit["common_repository"]
snapshot = audit["common_commit"]
require(common == "storytold/craft-common-actions" and is_sha(snapshot), "Invalid common workflow snapshot")

rows = audit["actions"]
actions = {row["source_ref"]: row for row in rows}
require(len(rows) == len(actions) == 31, "Expected 31 distinct action declarations")
for reference, action in actions.items():
    location, pin = reference.rsplit("@", 1)
    owner, repository, *path = location.split("/")
    identity = f"{owner}/{repository}"
    expected_commit = snapshot if identity == common and pin == "main" else pin
    expected_path = "/".join([*path, "action.yml"])
    require(action["repository"] == identity and action["commit"] == expected_commit
            and is_sha(expected_commit) and is_sha(action["blob"]),
            f"Invalid reference or blob: {reference}")
    require(action["path"] == expected_path or action["path"] == expected_path.removesuffix(".yml") + ".yaml",
            f"Unexpected action declaration path: {reference}")
    require(action["runs_using"] in {"node24", "composite"}, f"Runtime outside audited set: {reference}")
    require(action["runs_using"] == "composite" or not action["uses"],
            f"Unexpected nested actions in a JavaScript declaration: {reference}")

expected = {
    "ci": ("gate", {"node24": 9, "composite": 13}),
    "freebsd": ("freebsd", {"node24": 6, "composite": 5}),
    "windows-arm64": ("windows-arm64", {"node24": 5, "composite": 5}),
}
roots = audit["roots"]
require(len(roots) == len(expected) and {root["entry"] for root in roots} == set(expected),
        "Wrong set of workflow entry points")

reachable_from = {ref: set() for ref in actions}
for root in roots:
    entry = root["entry"]
    workflow, counts = expected[entry]
    require(root["local_path"] == f".github/workflows/{entry}.yml"
            and root["workflow_path"] == f".github/workflows/{workflow}.yml"
            and root["workflow_ref"] == f'{common}/{root["workflow_path"]}@main'
            and is_sha(root["workflow_blob"]), f"Wrong workflow identity: {entry}")
    contents = (repo / root["local_path"]).read_bytes()
    require(git_blob_id(contents) == root["local_blob"], f"Local workflow changed: {entry}")
    references = re.findall(r"^\s*(?:-\s*)?uses:\s+([^\s#]+)", contents.decode("utf-8"), re.MULTILINE)
    require(references == [root["workflow_ref"]], f"Local entry point changed: {entry}")
    pending = list(root["uses"])
    seen = set()
    while pending:
        reference = pending.pop()
        require(reference in actions, f"Missing action declaration: {reference}")
        if reference in seen:
            continue
        seen.add(reference)
        reachable_from[reference].add(entry)
        pending.extend(actions[reference]["uses"])
    actual_counts = dict(Counter(actions[reference]["runs_using"] for reference in seen))
    require(actual_counts == root["counts"] == counts, f"Reachability totals changed: {entry}")
    print(f"{entry}: {len(seen)} declarations ({counts['node24']} node24, {counts['composite']} composite)")

for reference, entries in reachable_from.items():
    require(entries and entries == set(actions[reference]["reachable_from"]),
            f"Unreachable or misattributed declaration: {reference}")
require(Counter(row["runs_using"] for row in rows) == {"node24": 10, "composite": 21},
        "Global runtime totals changed")
print("Snapshot: 3 workflows, 31 distinct declarations, 10 node24, 21 composite")
