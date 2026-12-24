#!/usr/bin/env bash
# One part of the tests, so that several machines can share them: part.sh rest | 0 | 1 | 2 | 3 | 4
# The numbers deal out the long tests of steady.rs, "rest" is everything else. All six together are `cargo test --release`.
set -euo pipefail
cd "$(dirname "$0")/.."
parts=5
if [ "$1" = rest ]; then
  files=()
  for f in tests/*.rs; do
    n=$(basename "$f" .rs)
    [ "$n" = steady ] || files+=(--test "$n")
  done
  cargo build --release --examples
  cargo test --release --lib --bins "${files[@]}"
  cargo test --release --doc
else
  mine=()
  i=0
  while read -r name; do
    [ $((i % parts)) = "$1" ] && mine+=("$name")
    i=$((i + 1))
  done < <(cargo test --release --test steady -- --list | tr -d '\r' | sed -n 's/: test$//p')
  [ ${#mine[@]} -gt 0 ] || { echo "no tests in part $1"; exit 1; }
  cargo test --release --test steady -- --exact "${mine[@]}"
fi
