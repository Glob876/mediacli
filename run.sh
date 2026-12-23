#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$PROJECT_DIR"

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
    echo "Usage: ./run.sh [MediaCLI arguments]"
    echo "       ./run.sh --gui | -g | -e [GUI arguments]"
    echo "Without arguments, builds and starts the terminal interface."
    exit 0
fi

START_GUI=0
if [ "${1:-}" = "--gui" ] || [ "${1:-}" = "-g" ] || [ "${1:-}" = "--electron" ] || [ "${1:-}" = "-e" ]; then
    START_GUI=1
    shift
fi

mkdir -p dist
LOG_FILE="$PROJECT_DIR/dist/run.log"
: > "$LOG_FILE"
trap 'echo "Launch failed. See $LOG_FILE" >&2' ERR

command -v cargo >/dev/null 2>&1 || { echo "cargo not found in PATH" >&2; exit 1; }

BIN_NAME=mediacli
case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*) BIN_NAME=mediacli.exe ;;
esac
TARGET_PATH="$PROJECT_DIR/dist/$BIN_NAME"

# Cargo tracks source changes, compiler options and dependency changes itself.
echo "Building MediaCLI..."
cargo_options=()
if [ -t 2 ]; then
    cargo_options+=(--config 'term.progress.when="always"' --config "term.progress.width=${COLUMNS:-80}")
fi
cargo "${cargo_options[@]}" build --release --locked 2>&1 | tee -a "$LOG_FILE" >&2
temporary_path=$(mktemp "$PROJECT_DIR/dist/.mediacli.XXXXXX")
trap 'rm -f "$temporary_path"' EXIT
cp -p "target/release/$BIN_NAME" "$temporary_path"
mv -f "$temporary_path" "$TARGET_PATH"
trap - EXIT

if [ "$START_GUI" -eq 1 ]; then
    exec "$TARGET_PATH" gui "$@"
fi

exec "$TARGET_PATH" "$@"
