#!/bin/bash
# What the instructions of SQLite are for, counted exactly. Not for main.
set -e
sudo apt-get install -y --no-install-recommends valgrind > /dev/null
names=()
while read -r name commit; do
  dir=$RUNNER_TEMP/$name
  git worktree add -q --detach "$dir" "$commit"
  ln -s "$PWD/.tools" "$dir/.tools"
  python3 -I - "$dir/harness/src/programs.rs" <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = s.index("        std::thread::scope(|scope| -> Result<()> {"); b = s.index("    pub fn blood(&self)")
s = s[:a] + "        programs.build_blood(tools)\n    }\n\n" + s[b:]
open(p, "w").write(s)
P
  (cd "$dir" && RUSTFLAGS=-Awarnings cargo build --release > "$name.log" 2>&1 && RUSTFLAGS=-Awarnings cargo harness converter >> "$name.log" 2>&1 && RUSTFLAGS=-Awarnings cargo harness build-programs >> "$name.log" 2>&1) || { tail -30 "$dir/$name.log"; exit 1; }
  cd "$dir/target/harness"
  for reps in 1 2; do valgrind --tool=callgrind --dump-instr=yes --callgrind-out-file=$RUNNER_TEMP/$name.$reps blood/app/bench sqlite $reps 2> $RUNNER_TEMP/$name.$reps.txt || { tail -20 $RUNNER_TEMP/$name.$reps.txt; exit 1; }; done
  objdump -d --no-show-raw-insn blood/app/bench > $RUNNER_TEMP/$name.dis
  cd - > /dev/null
  echo "=== $name"; python3 -I kinds.py $RUNNER_TEMP/$name.1 $RUNNER_TEMP/$name.2 $RUNNER_TEMP/$name.dis
done < ab.txt
