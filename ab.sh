#!/bin/bash
# The same benchmark, made by several versions of the converter, by turns on one host. Not for main.
set -e
grep -m1 "CPU part" /proc/cpuinfo
sudo apt-get install -y --no-install-recommends "linux-tools-$(uname -r)" > /dev/null; sudo sysctl -qw kernel.perf_event_paranoid=-1
names=()
# Lets a script change what the converter has written.
after() {
  [ -n "$2" ] || return 0
  c=$1/target/converter/wasm2blood; mv "$c" "$c.itself"
  printf '#!/bin/sh\n"%s.itself" "$@" || exit 1\nexec python3 -I "%s/apart.py" "$3" %s\n' "$c" "$PWD_AT_START" "$2" > "$c"; chmod +x "$c"
}
PWD_AT_START=$PWD
while read -r name commit apart; do
  dir=$RUNNER_TEMP/$name
  git worktree add -q --detach "$dir" "$commit"
  if [ ! -f "$dir/harness/blood.txt" ]; then
    ln -s "$PWD/.tools" "$dir/.tools"
  elif [ -n "$newer" ]; then
    ln -s "$newer" "$dir/.tools"
  else
    # Pinned to another Blood.
    newer=$dir/.tools; mkdir "$newer"; cp -r .tools/bin .tools/samples .tools/spec "$newer"; rm "$newer/bin/blood"
    (cd "$dir" && cargo harness setup)
  fi
  # Only the programs made with Blood.
  python3 -I - "$dir/harness/src/programs.rs" <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = s.index("        std::thread::scope(|scope| -> Result<()> {"); b = s.index("    pub fn blood(&self)")
s = s[:a] + "        programs.build_blood(tools)\n    }\n\n" + s[b:]
open(p, "w").write(s)
P
  (cd "$dir" && RUSTFLAGS=-Awarnings cargo build --release > "$name.log" 2>&1 && RUSTFLAGS=-Awarnings cargo harness converter >> "$name.log" 2>&1 && after "$dir" "$apart" && RUSTFLAGS=-Awarnings cargo harness build-programs >> "$name.log" 2>&1) || { tail -30 "$dir/$name.log"; exit 1; }
  names+=("$name=$dir/target/harness")
done < ab.txt
python3 -I ab.py "${names[@]}"
if [ "$HOST" = 1 ]; then
  sudo apt-get install -y --no-install-recommends valgrind > /dev/null
  for n in "${names[@]}"; do
    cd "${n#*=}"; for reps in 1 2; do valgrind --tool=callgrind --dump-instr=yes --callgrind-out-file=$RUNNER_TEMP/cg.$reps blood/app/bench sqlite $reps 2> $RUNNER_TEMP/cg.txt || { tail -20 $RUNNER_TEMP/cg.txt; exit 1; }; done
    objdump -d --no-show-raw-insn blood/app/bench > $RUNNER_TEMP/cg.dis; cd - > /dev/null
    echo "=== ${n%%=*}"; python3 -I kinds.py $RUNNER_TEMP/cg.1 $RUNNER_TEMP/cg.2 $RUNNER_TEMP/cg.dis
  done
fi
