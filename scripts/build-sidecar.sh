#!/usr/bin/env bash
# Build the prologue CLI and stage it where Tauri's bundler expects external
# binaries: src-tauri/binaries/prologue-cli-<target-triple>. The bundler
# strips the triple suffix, producing Contents/MacOS/prologue-cli inside the
# .app. The name must differ from the main app binary (Prologue) in more than
# case: on the default case-insensitive APFS they'd be the same file and one
# would silently overwrite the other in the bundle.
set -euo pipefail

cd "$(dirname "$0")/.."

# Non-interactive shells on this machine don't have cargo on PATH.
command -v cargo >/dev/null 2>&1 || export PATH="$HOME/.cargo/bin:$PATH"

TRIPLE="${TAURI_ENV_TARGET_TRIPLE:-$(rustc --print host-tuple)}"
# The triple is spliced into rm/cp staging paths below — keep it a plain
# filename token so a hostile build env can't traverse out of binaries/.
if [[ ! "$TRIPLE" =~ ^[A-Za-z0-9_.-]+$ || "$TRIPLE" == "." || "$TRIPLE" == ".." ]]; then
  echo "invalid target triple: '$TRIPLE'" >&2
  exit 1
fi

mkdir -p src-tauri/binaries
SUFFIX=""
[[ "$TRIPLE" == *-windows-* ]] && SUFFIX=".exe"
STAGED="src-tauri/binaries/prologue-cli-$TRIPLE$SUFFIX"
rm -f "$STAGED"
trap 'rm -f "$STAGED"' ERR

cargo build --release -p prologue --manifest-path src-tauri/Cargo.toml --target "$TRIPLE"
TARGET_DIR="$(cargo metadata --no-deps --format-version 1 --manifest-path src-tauri/Cargo.toml |
  node -e 'let data=""; process.stdin.on("data", chunk => data += chunk); process.stdin.on("end", () => console.log(JSON.parse(data).target_directory));')"
case "$OSTYPE" in
  msys* | cygwin*) TARGET_DIR="$(cygpath -u "$TARGET_DIR")" ;;
esac
cp "$TARGET_DIR/$TRIPLE/release/prologue$SUFFIX" "$STAGED"
chmod 755 "$STAGED"
trap - ERR
echo "sidecar staged: $STAGED"
