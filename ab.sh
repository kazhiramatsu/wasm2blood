#!/bin/bash
# The same benchmark, made by several versions of the converter, by turns on one host. Not for main.
set -e
grep -m1 "CPU part" /proc/cpuinfo
sudo apt-get install -y --no-install-recommends lld "linux-tools-$(uname -r)" > /dev/null; sudo sysctl -qw kernel.perf_event_paranoid=-1
names=()
while read -r name commit; do
  dir=$RUNNER_TEMP/$name
  git worktree add -q --detach "$dir" "$commit"
  ln -s "$PWD/.tools" "$dir/.tools"
  # Only the programs made with Blood.
  python3 -I - "$dir/harness/src/programs.rs" <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = s.index("        std::thread::scope(|scope| -> Result<()> {"); b = s.index("    pub fn blood(&self)")
s = s[:a] + "        programs.build_blood(tools)\n    }\n\n" + s[b:]
open(p, "w").write(s)
P
  (cd "$dir" && RUSTFLAGS=-Awarnings cargo build --release > "$name.log" 2>&1 && RUSTFLAGS=-Awarnings cargo harness converter >> "$name.log" 2>&1 && RUSTFLAGS=-Awarnings cargo harness build-programs >> "$name.log" 2>&1) || { tail -30 "$dir/$name.log"; exit 1; }
  names+=("$name=$dir/target/harness")
done < ab.txt
sudo apt-get install -y --no-install-recommends valgrind > /dev/null
for work in zstd json sqlite; do
  args=()
  for n in "${names[@]}"; do
    d=$RUNNER_TEMP/cg.$work.${n%%=*}; mkdir -p "$d"; cd "${n#*=}"
    for reps in one:1 two:2; do valgrind --tool=callgrind --dump-instr=yes --callgrind-out-file=$d/${reps%:*} blood/app/bench $work ${reps#*:} 2> $d/log || { tail -20 $d/log; exit 1; }; done
    objdump -d --no-show-raw-insn blood/app/bench > $d/dis; cd - > /dev/null; args+=("${n%%=*}=$d")
  done
  echo "=== $work"; python3 -I delta.py "${args[@]}"
done
