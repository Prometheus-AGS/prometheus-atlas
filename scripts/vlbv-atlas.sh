#!/usr/bin/env bash
# One contract invocation; no retry or hidden build.
set -euo pipefail
cd "$(dirname "$0")/.."
exec python3 tests/vlbv/drive.py "$@"
