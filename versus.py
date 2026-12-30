# versus.py COUNTS MODULE.wasm BLOOD.dis PACKAGE: instructions of each function in both programs, by callgrind. Not for main.
import collections, os, re, subprocess, sys
source = open('kinds.py').read(); scope = {'collections': collections, 're': re}
prefix, module, bdis, package = sys.argv[1:]
def counts(path, ours):
    n = collections.Counter(); at = 0; skip = False; obj = ''; objs = {}
    for l in open(path, errors='replace'):
        if l.startswith('ob='):
            m = re.match(r'ob=\((\d+)\)(?: (.*))?', l); objs.setdefault(m[1], (m[2] or '').strip()); obj = objs[m[1]]; continue
        if l.startswith('cob='):
            m = re.match(r'cob=\((\d+)\)(?: (.*))?', l); objs.setdefault(m[1], (m[2] or '').strip()); continue
        if l.startswith('calls='): skip = True; continue
        m = re.match(r'(0x[0-9a-f]+|\+\d+|-\d+|\*) (\S+) (\d+)', l)
        if not m: continue
        a = m[1]; at = int(a, 16) if a[0] == '0' else at if a == '*' else at + int(a)
        if skip: skip = False; continue
        if ours(obj): n[at] += int(m[3])
    return n
def difference(engine, ours):
    one, two = (counts(f'{prefix}.{engine}.{i}', ours) for i in (1, 2)); return {a: two[a] - one[a] for a in two if two[a] > one[a]}
def disassembly(lines):
    out = []; f = None
    for l in lines:
        m = re.match(r'([0-9a-f]+) <(.*)>:', l)
        if m: f = m[2]; continue
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)', l)
        if m: out.append((int(m[1], 16), m[2].split('//')[0].strip(), f))
    return out
# WAVM's module: the machine code is an object file in a custom section. Its functions leave out the imports.
b = open(module, 'rb').read(); at = 8; imported = 0
def number():
    global at
    v = s = 0
    while True:
        x = b[at]; at += 1; v |= (x & 127) << s; s += 7
        if x < 128: return v
while at < len(b):
    kind = b[at]; at += 1; size = number(); end = at + size
    if kind == 0:
        n = number(); name = b[at:at + n]; at += n
        if name == b'wavm.precompiled_object': open(prefix + '.o', 'wb').write(b[at:end])
    elif kind == 2:
        for _ in range(number()):
            for _ in range(2): n = number(); at += n
            what = b[at]; at += 1
            if what == 0: number(); imported += 1
            elif what == 1: at += 1; f = number(); number(); f & 1 and number()
            elif what == 2: f = number(); number(); f & 1 and number()
            elif what == 3: at += 2
    at = end
wavm = disassembly(subprocess.run(['objdump', '-d', '--no-show-raw-insn', prefix + '.o'], capture_output=True, text=True).stdout.splitlines())
print('functions of WAVM', len({f for _, _, f in wavm}), 'imports', imported, [f for f in dict.fromkeys(f for _, _, f in wavm)][:4])
raw = difference('wavm', lambda o: not o or o == '???')
low, high = min(raw), max(raw); print('addresses without a file', len(raw), hex(low), hex(high), sum(raw.values()) / 1e6)
starts = [a for i, (a, _, f) in enumerate(wavm) if i == 0 or wavm[i - 1][2] != f]
best = max(((sum(1 for a in starts if a + base in raw), base) for base in range((low - wavm[-1][0]) & ~4095, low + 4096, 4096) if base + wavm[-1][0] >= low), default=(0, 0))
base = best[1]; inside = {a: raw.get(a + base, 0) for a, _, _ in wavm}
print('base', hex(base), 'functions reached', best[0], 'instructions found', sum(inside.values()) / 1e6)
blood = disassembly(open(bdis)); bcount = difference('blood', lambda o: o.endswith('/bench'))
# The kinds, as kinds.py tells them apart.
body = source[source.index('traps = set()'):source.index('total = sum(kind.values())')]
def kinds(ins, n):
    s = {'ins': ins, 'n': n, 're': re, 'collections': collections}; exec(body, s); return s['per'], s['entries'], s['kind']
wper, wentry, wkind = kinds(wavm, inside); bper, bentry, bkind = kinds(blood, bcount)
def index(f):
    m = re.search(r'functionDef(\d+)', f or '')
    if m: return int(m[1]) + imported
    m = re.match(rf'blood\${package}_{package}\.x(\d+)(_[0-9a-f]+)?\$', f or '')
    return int(m[1]) if m else None
def merged(per, entry):
    out = collections.defaultdict(collections.Counter); e = collections.Counter(); rest = collections.Counter()
    for f, c in per.items():
        i = index(f)
        if i is None: rest[re.sub(r'\$[0-9a-f]{20,}$', '', f or '?')] += sum(c.values()); continue
        out[i].update(c); e[i] += entry[f]
    return out, e, rest
w, we, wrest = merged(wper, wentry); o, oe, orest = merged(bper, bentry); total = lambda c: sum(c.values()) / 1e6
print(f'WAVM {total(wkind):.1f} M, {sum(we.values()) / 1e6:.2f} M calls; Blood {total(bkind):.1f} M, {sum(oe.values()) / 1e6:.2f} M calls')
for k in sorted(set(wkind) | set(bkind), key=lambda k: -abs(wkind[k] - bkind[k])): print(f'  {k:32} WAVM {wkind[k] / 1e6:8.2f}  Blood {bkind[k] / 1e6:8.2f}  {(bkind[k] - wkind[k]) / 1e6:+8.2f}')
print('others in Blood', [(f[-40:], round(v / 1e6, 2)) for f, v in orest.most_common(14)]); print('others in WAVM', [(f[-40:], round(v / 1e6, 2)) for f, v in wrest.most_common(8)])
print('functions: WAVM M, k calls; Blood M, k calls; difference')
for i in sorted(set(w) | set(o), key=lambda i: -abs(total(o[i]) - total(w[i])))[:45]:
    d = {k: (o[i][k] - w[i][k]) / 1e6 for k in set(o[i]) | set(w[i])}; top = sorted(d.items(), key=lambda q: -abs(q[1]))[:6]
    print(f'  {i:5} {total(w[i]):8.2f} {we[i] / 1e3:8.1f}  {total(o[i]):8.2f} {oe[i] / 1e3:8.1f}  {total(o[i]) - total(w[i]):+8.2f} ', ', '.join(f'{k} {v:+.1f}' for k, v in top))
