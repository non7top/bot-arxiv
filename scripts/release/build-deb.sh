#!/usr/bin/env bash
# Builds the Debian package from a release archive, so the .deb carries the
# exact binary that was attested and signed.
#
# Usage: build-deb.sh ARCHIVE VERSION OUTPUT_DIR
#   ARCHIVE     agent-session-grep-<tag>-x86_64-unknown-linux-gnu.tar.gz
#   VERSION     plain X.Y.Z (the tag without the leading v)
#
# SOURCE_DATE_EPOCH, when set, fixes the file times inside the package.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: $0 ARCHIVE VERSION OUTPUT_DIR" >&2
  exit 2
fi
archive=$1
version=$2
out=$3

if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "version must be plain X.Y.Z, got: $version" >&2
  exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/unpacked" "$work/pkg"
tar -xzf "$archive" -C "$work/unpacked" --strip-components=1

doc="$work/pkg/usr/share/doc/agent-session-grep"
install -d "$work/pkg/DEBIAN" "$work/pkg/usr/bin" "$doc"
install -m 0755 "$work/unpacked/bin/agent-session-grep" "$work/pkg/usr/bin/agent-session-grep"
ln -s agent-session-grep "$work/pkg/usr/bin/asg"
for f in README.md CHANGELOG.md SECURITY.md NOTICE LICENSE-MIT LICENSE-APACHE \
  THIRD-PARTY-DEPENDENCIES.csv; do
  install -m 0644 "$work/unpacked/$f" "$doc/$f"
done
gzip -9n "$doc/CHANGELOG.md"

installed_size=$(du -sk --exclude=DEBIAN "$work/pkg" | cut -f1)
cat > "$work/pkg/DEBIAN/control" <<EOF
Package: agent-session-grep
Version: ${version}
Architecture: amd64
Maintainer: non7top <non7top@users.noreply.github.com>
Installed-Size: ${installed_size}
Depends: libc6 (>= 2.35), libgcc-s1
Section: utils
Priority: optional
Homepage: https://github.com/non7top/bot-arxiv
Description: search local AI coding-agent session transcripts
 Indexes the session transcripts of AI coding agents into a local SQLite
 database and searches them from a CLI, an MCP server or a loopback web UI.
 Installs the agent-session-grep command and its asg alias.
EOF

find "$work/pkg" -type d -exec chmod 0755 {} +

if [ -n "${SOURCE_DATE_EPOCH:-}" ]; then
  find "$work/pkg" -exec touch -h -d "@${SOURCE_DATE_EPOCH}" {} +
fi

mkdir -p "$out"
dpkg-deb --root-owner-group --build "$work/pkg" "$out/agent-session-grep_${version}_amd64.deb"
