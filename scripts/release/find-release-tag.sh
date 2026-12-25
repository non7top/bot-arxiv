#!/usr/bin/env bash
# Print the newest vX.Y.Z tag whose GitHub release has no assets yet, or nothing.
#
# release-please creates the tag on the release commit, which is not always the
# commit that the triggering workflow run reports, so the tag is found from the
# release state instead of from a commit.
set -euo pipefail

tag="$(git tag --list 'v*' --sort=-v:refname | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -n 1 || true)"
if [ -z "$tag" ]; then
  exit 0
fi

if ! assets="$(gh release view "$tag" --json assets --jq '.assets | length' 2>&1)"; then
  case "$assets" in
    *"release not found"*) assets=0 ;;
    *)
      echo "gh release view $tag failed: $assets" >&2
      exit 1
      ;;
  esac
fi

if [ "$assets" = "0" ]; then
  echo "$tag"
fi
