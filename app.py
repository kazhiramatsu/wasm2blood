# The program of the benchmark, with SQLite alone. Not for main.
import re, sys
root = sys.argv[1]; w = root + '/w'
stubs = open(w + '/sqlite/imports.blood').read(); out = ''
for s in re.split(r'(?<=\n}\n)', stubs):
    out += s.replace('  assert false\n', '').replace('  0i32\n}', '  -44i32\n}' if '___syscall_openat(' in s else '  0i32\n}')
assert '-44i32' in out
open(w + '/sqlite/imports.blood', 'w').write(out)
s = re.sub(r'^// (HASH|ZSTD|CJSON|HEAP) .*?^// END\n', '', open(root + '/harness/programs/bench.blood').read(), flags=re.M | re.S)
s = s[:s.index('priv fn run_instances')].rstrip()
s = re.sub(r'\n///[^\n]*$', '', s)
run = re.search(r'^priv fn run_sqlite[^\n]*', s, re.M)[0]
call = 'run_sqlite(1u64)?'
if 'sqlite.Wasi' in run: call = 'provide { sqlite.Wasi.Nothing } { ' + call + ' }'
s += '\n\npub fn main() needs { std.sys.Stdio, std.sys.Fs } fails { std.sys.IoError } { ' + call + ' }\n'
open(w + '/app/main.blood', 'w').write(s)
open(w + '/app/package.blood', 'w').write('Package {\n    name: "bench"\n    version: "0.1.0"\n    entry: "bench.main"\n    deps: [Dep { name: "sqlite", source: .Path { path: "../sqlite" }, caps: [] }]\n}\n')
open(w + '/workspace.blood', 'w').write('Workspace {\n    members: ["sqlite", "app"]\n}\n')
