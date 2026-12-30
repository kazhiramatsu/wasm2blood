#!/bin/bash
# Exact instruction counts of each function, made by wasm2blood and by WAVM. Not for main.
set -e
sudo apt-get install -y --no-install-recommends valgrind > /dev/null &
python3 -I - harness/src/programs.rs <<'P'
import sys
p = sys.argv[1]; s = open(p).read()
a = s.index("        std::thread::scope(|scope| -> Result<()> {"); b = s.index("    pub fn blood(&self)")
s = s.replace('.arg("compile")', '.args(["compile", "--target-arch", "aarch64", "--target-os", "linux", "--target-cpu", "neoverse-n1"])')
a = s.index("        std::thread::scope(|scope| -> Result<()> {"); b = s.index("    pub fn blood(&self)")
open(p, "w").write(s[:a] + "        programs.build_wavm(tools)?;\n        programs.build_blood(tools)\n    }\n\n" + s[b:])
P
export RUSTFLAGS=-Awarnings
(cargo build --release && cargo harness converter && cargo harness build-programs) > build.log 2>&1 || { tail -30 build.log; .tools/wavm/bin/wavm compile --help; exit 1; }
wait
cd target/harness; T=$RUNNER_TEMP
objdump -d --no-show-raw-insn blood/app/bench > $T/blood.dis &
# WAVM compiles its entry thunks when it starts, for the CPU it finds: show it one without SVE, which valgrind does not know.
sed -E 's/^(CPU part.*: ).*/\10xd0c/; s/^(Features.*: ).*/\1fp asimd evtstrm aes pmull sha1 sha2 crc32 atomics fphp asimdhp cpuid asimdrdm lrcpc dcpop asimddp/' /proc/cpuinfo > $T/cpuinfo
sudo mount --bind $T/cpuinfo /proc/cpuinfo; grep -m2 'CPU part\|Features' /proc/cpuinfo
for work in ${WORKS:-sqlite json}; do
  for engine in blood wavm; do
    program=blood/app/bench; [ $engine = wavm ] && program=./wavm-bench
    for reps in 1 2; do valgrind --tool=callgrind --smc-check=all-non-file --dump-instr=yes --callgrind-out-file=$T/$work.$engine.$reps $program $work $reps > $T/$work.$engine.$reps.txt 2>&1 || tail -5 $T/$work.$engine.$reps.txt; done &
  done
  wait
done
cd - > /dev/null
for work in ${WORKS:-sqlite json}; do module=$work; [ $work = json ] && module=cjson; echo "=== $work"; python3 -I versus.py $T/$work target/harness/wavm/$module.wasm $T/blood.dis $module; done
