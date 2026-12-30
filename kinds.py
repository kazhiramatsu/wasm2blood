# kinds.py ONCE TWICE DISASSEMBLY: exact counts of instructions, by what they are for. The difference of two runs leaves the start out.
import collections, re, sys
def counts(path):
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
        if obj.endswith('/bench'): n[at] += int(m[3])
    return n
one, two = counts(sys.argv[1]), counts(sys.argv[2])
n = {a: two[a] - one[a] for a in two if two[a] > one[a]}
ins = []; fn = {}; cur = None; index = {}
for l in open(sys.argv[3]):
    m = re.match(r'([0-9a-f]+) <(.*)>:', l)
    if m: cur = m[2]; continue
    m = re.match(r'\s*([0-9a-f]+):\s+(.*)', l)
    if m: index[int(m[1], 16)] = len(ins); ins.append((int(m[1], 16), m[2].split('//')[0].strip(), cur))
hit = sum(v for a, v in n.items() if a in index); total = sum(n.values())
if hit < total / 2: # position independent: addresses are those in the file, or moved by a constant
    print('addresses do not match', hex(min(n)), hex(ins[0][0]))
traps = set()
for i, (a, x, f) in enumerate(ins):
    if re.match(r'bl\s.*(_blood_trap|bounds_check|panic|trap_)', x):
        j = i
        while j > 0 and ins[j - 1][2] == f and not re.match(r'(b|ret|br|bl)\s?', ins[j - 1][1].split()[0] + ' ') and i - j < 8: j -= 1
        for k in range(j, i + 1): traps.add(ins[k][0])
kind = collections.Counter(); per = collections.defaultdict(collections.Counter); entries = collections.Counter()
for i, (a, x, f) in enumerate(ins):
    c = n.get(a, 0)
    if not c: continue
    op = x.split()[0]; near = [ins[k][1] for k in range(max(0, i - 6), i) if ins[k][2] == f]; after = [ins[k][1] for k in range(i + 1, min(len(ins), i + 3))]
    length = lambda r: any(re.match(rf'movk\s+{r}, #0x1, lsl #32', y) for y in near)
    first = i == 0 or ins[i - 1][2] != f
    if first: entries[f] += c
    regs = re.findall(r'\b[xw]\d+\b', x)
    if re.match(r'mov\s+x\d+, #0x1000000\b', x) or re.match(r'movk\s+x\d+, #0x1, lsl #32', x): k = 'length of the memory: load'
    elif op == 'cmp' and len(regs) == 2 and length(regs[1]): k = 'length of the memory: compare'
    elif op == 'b.ne' and near and re.match(r'cmp', near[-1]) and any('lsl #32' in y for y in near[-3:]): k = 'length of the memory: branch'
    elif re.match(r'(b\.\w+|cbn?z|tbn?z)\s', x) and any(int(t, 16) in traps for t in re.findall(r'([0-9a-f]{4,}) <', x)): k = 'other checks: branch'
    elif re.match(r'(st|ld)[pr]\s', x) and re.search(r'\[(sp|x29)', x): k = ('stack: write' if op[0] == 's' else 'stack: read')
    elif re.match(r'(st|ld)', x): k = 'memory: ' + ('write' if op[0] == 's' else 'read')
    elif re.match(r'mov\s+[xw]\d+, [xw]\d+$', x): k = 'move between registers'
    elif re.match(r'(mov|movk|movn|movz|adrp|adr)\s', x): k = 'constants'
    elif re.match(r'(b\.\w+|cbn?z|tbn?z|b|br)\s', x): k = 'branches'
    elif re.match(r'(bl|blr|ret)\b', x): k = 'calls and returns'
    elif re.match(r'(cmp|cmn|tst|ccmp|ccmn)', x): k = 'comparisons'
    elif re.match(r'(uxt|sxt|and|ubfx|sbfx|ubfiz|sbfiz|sxtw|uxtw)', x): k = 'masks and extensions'
    elif re.search(r'(sp|x29)', x): k = 'stack pointer'
    else: k = 'arithmetic'
    kind[k] += c; per[f][k] += c
total = sum(kind.values())
print(f'{total / 1e6:.1f} M instructions, {sum(entries.values()) / 1e6:.2f} M calls')
for k, v in kind.most_common(): print(f'  {k:32} {v / 1e6:8.2f} M {100 * v / total:5.1f}%')
name = lambda f: re.sub(r'(_[0-9a-f]{30,})?\$[0-9a-f$]+$', '', f)[-34:]
print('functions: million instructions, thousand calls, each; then the kinds')
for f, c in sorted(per.items(), key=lambda q: -sum(q[1].values()))[:60]:
    s = sum(c.values()); e = entries[f]
    print(f'  {name(f):34} {s / 1e6:7.2f} {e / 1e3:9.1f} {s / e if e else 0:9.1f} ', ', '.join(f'{k} {100 * v / s:.0f}' for k, v in c.most_common(9)))
