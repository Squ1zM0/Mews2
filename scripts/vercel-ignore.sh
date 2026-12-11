#!/bin/bash
# Vercel Ignored Build Step (Freddy, Dec 11, 2026): skip the build when
# only the clip tunnel pointer changed since the last successful
# deployment. Exit 0 = skip, exit 1 = build. Lives in a script because
# vercel.json ignoreCommand is capped at 256 characters.
# Fallback to HEAD^ when the previous deployment SHA is not in the
# shallow clone (many pointer commits since the last build).
base="${VERCEL_GIT_PREVIOUS_SHA:-}"
if [ -n "$base" ] && git cat-file -e "${base}^{commit}" 2>/dev/null; then
  git diff --quiet "$base" HEAD -- . ":(exclude)ui/app/clip-tunnel.json"
else
  git diff --quiet HEAD^ HEAD -- . ":(exclude)ui/app/clip-tunnel.json"
fi
