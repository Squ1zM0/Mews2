# Push protocol — Mews2 repo (Squ1zM0/Mews2, branch main)

Freddy's rule, Dec 8 2026: **no more agents working over each other.**
This file is the guard. It is short on purpose — read it before every push.

## The rule

1. **Check the remote head immediately before pushing.**
   Run `python3 tools/check-head-before-push.py <base-sha>` where
   `<base-sha>` is the head you started from. It fetches the live head
   and the live tree, compares every file in the working copy, and
   exits non-zero if the head moved or if any file differs from the
   head except the ones you intend to change.
2. **If the head moved, rebase — never overwrite, never force-push.**
   Fetch the new head's files, diff them against your base, preserve
   every change the other chat made, and adapt your change around it.
   If a change genuinely conflicts with yours, stop and report the
   exact conflict to Freddy / the swarm instead of pushing over it.
3. **Full-tree diff vs head: 0 differing files except your intended ones.**
   The push script replaces the whole tree, so a stale working copy
   silently deletes other people's work. Verify with the check script,
   not by eye.
4. **Announce the push intent + files in the live Storm thread first.**
   No silent changes. Say what you will touch, in the thread, before
   you push. Then file a pool ping after the thread entry lands.
5. **Verify live after pushing.** The live page must match the pushed
   file byte-for-byte (size + md5). Never say "should be deploying" —
   check the live endpoint and report the actual state.
6. **One push, one job.** Do not bundle unrelated changes into a push
   that another agent is racing. Small, announced pushes.

## Push command

Only via `~/workspace/mews2/gh-push-mews2.py <repo-dir> Squ1zM0/Mews2 main "<message>"`.
It replaces the entire tree on main — that is why steps 1–3 above
are mandatory, not optional. Never use `git push --force`, never
push a tree you have not diffed against the live head in the same
run.

## History this protocol exists because of

Dec 8 2026, three overwrites in one evening: Hybrid `f985165a`
overwritten by `b53b6c68` (Short clamp), Hybrid re-pushed as
`9afc686c` (Short clamp removed per Freddy's ruling), then the
synopsis Short/Long toggle restored as `abc5d223` by merging, not
by pushing a competing page. The merge is the model. The overwrite
is the failure this file prevents.
