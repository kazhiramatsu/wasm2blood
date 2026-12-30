#!/bin/bash
# The IR of the benchmark with SQLite only, made by several versions of the converter. Not for main.
set -e
dirs=(); top=$PWD
while read -r name commit; do
  dir=$RUNNER_TEMP/$name
  git worktree add -q --detach "$dir" "$commit"
  ln -s "$PWD/.tools" "$dir/.tools"
  (cd "$dir" && RUSTFLAGS=-Awarnings cargo build -q --release)
  mkdir -p "$dir/w/app/ir"
  "$dir/target/release/wasm2blood" "$top/.tools/samples/sqlite.wasm" -o "$dir/w/sqlite" | head -1
  python3 -I app.py "$dir"
  (cd "$dir/w/app" && "$top/.tools/bin/blood" build --release --emit ir bench.main -o ir | tail -1)
  dirs+=("$dir/w/app/ir")
done < ab.txt
python3 -I units.py "${dirs[@]}"
