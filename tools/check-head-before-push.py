#!/usr/bin/env python3
"""Pre-push gate for Squ1zM0/Mews2 (branch main).

Usage: check-head-before-push.py <base-sha> [intended-file ...]

Fetches the live remote head and the live tree, compares every file
in the working copy against it, and aborts (exit 1) unless:
  - the remote head is still <base-sha>, AND
  - every file that differs from the remote tree is in the
    intended-file list.

This is the guard against the Dec 8 2026 overwrites: the push script
replaces the whole tree, so a stale working copy silently deletes
other agents' work. Run this immediately before every push. If it
fails, rebase on the new head and run it again — never force-push.

Requires the custom.github-mews2-push credential (same as
gh-push-mews2.py). Prints nothing secret.
"""
import hashlib
import json
import os
import sys
import urllib.request

sys.path.insert(0, "/opt/muse/skills/custom-connector-setup/bin")
from dynamic_credentials import add_surrogate_to_request, read_response_body

BASE = "https://api.github.com"
REPO = "Squ1zM0/Mews2"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SKIP_DIRS = {".git", "node_modules", ".next", "out", ".vercel",
             "target", ".cargo-home", "dist"}
SKIP_SUFFIXES = (".log", ".wasm", ".wasm.gz")


def api(path):
    req = urllib.request.Request(BASE + path, method="GET")
    req.add_header("Accept", "application/vnd.github+json")
    req.add_header("X-GitHub-Api-Version", "2022-11-28")
    add_surrogate_to_request(req, "custom.github-mews2-push",
                             allowed_hosts=["api.github.com"])
    with urllib.request.urlopen(req) as resp:
        return json.loads(read_response_body(resp) or "null")


def blob_sha(data):
    return hashlib.sha1(b"blob %d\x00" % len(data) + data).hexdigest()


def main():
    if len(sys.argv) < 2:
        print("Usage: check-head-before-push.py <base-sha> [intended-file ...]")
        return 2
    base_sha, intended = sys.argv[1], set(sys.argv[2:])
    ref = api(f"/repos/{REPO}/git/ref/heads/main")
    head = ref["object"]["sha"]
    print("remote head:", head)
    if head != base_sha:
        print(f"ABORT: head moved (base {base_sha} -> live {head}). "
              "Rebase on the new head first — never push over it.")
        return 1
    commit = api(f"/repos/{REPO}/git/commits/{head}")
    tree = api(f"/repos/{REPO}/git/trees/{commit['tree']['sha']}?recursive=1")
    remote = {t["path"]: t["sha"] for t in tree["tree"] if t["type"] == "blob"}
    local = {}
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            if name.endswith(SKIP_SUFFIXES):
                continue
            full = os.path.join(dirpath, name)
            rel = os.path.relpath(full, ROOT)
            local[rel] = blob_sha(open(full, "rb").read())
    differing = sorted(p for p in set(remote) | set(local)
                       if remote.get(p) != local.get(p))
    unexpected = [p for p in differing if p not in intended]
    print(f"files differing from head: {len(differing)}")
    for p in differing:
        print(f"  {'INTENDED ' if p in intended else 'UNEXPECTED'} {p}")
    if unexpected:
        print("ABORT: unexpected differences vs remote head. Your working "
              "copy is stale or contains unannounced changes. Sync first.")
        return 1
    print("OK: head matches base, only intended files differ. Safe to push.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
