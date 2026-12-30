# Which calls Blood's compiler can inline: reads the LLVM IR of each version. Not for main.
import re, glob, sys, collections, difflib
norm = lambda t: re.sub(r'(!\w+ )?!\d+|#\d+', '', re.sub(r'\$[0-9a-f]{32}|_[0-9a-f]{40,}', '', t))
bodies = []
for d in sys.argv[1:]:
    n = collections.Counter(); links = collections.Counter(); mine = {}; units = collections.Counter(); lost = collections.Counter(); attrs = collections.Counter()
    for f in sorted(glob.glob(d + '/*.ll')):
        t = open(f).read(); defined = {}
        at = dict(re.findall(r'^attributes (#\d+) = \{(.*?)\}', t, re.M))
        for m in re.finditer(r'^define ([^\n]*?)@"?([^"(\s]+)"?\(([^\n]*)\{\n(.*?)^\}', t, re.M | re.S):
            defined[m[2]] = 1
            k = re.search(r'sqlite_sqlite\.(\w+?)(_[0-9a-f]{40,})?\$', m[2])
            if not k: continue
            kind = 'specialised' if k[2] else 'plain'
            links[k[1][0] if re.match(r'[fx]\d', k[1]) else 'other', kind, m[1].split()[0]] += 1
            if m[1].split()[0] != 'available_externally':
                mine[k[1]] = (kind, norm(m[4]), len(re.findall(r'\n', m[4]))); units[f.split('-')[-1]] += len(m[4])
                a = ' '.join(w for w in re.sub(r'%\S+|"[^"]*"="[^"]*"|"[^"]*"|dereferenceable\(\d+\)|align \d+', '', m[3]).split())
                attrs[k[1][0], kind, re.sub(r'^.*\)', '', a)[:120]] += 1
        for m in re.finditer(r'call ([^@\n]*)@"?([^"(\s]+)"?\(', t):
            k = re.search(r'sqlite_sqlite\.(\w+?)(_[0-9a-f]{40,})?\$', m[2])
            if not k: continue
            what = k[1][0] if re.match(r'[fx]\d', k[1]) else 'other'
            here = 'here' if m[2] in defined else 'only declared'
            n[what, 'specialised' if k[2] else 'plain', here] += 1
            if here != 'here' and what != 'x': lost[k[1]] += 1
    print('==', d)
    for f in sorted(glob.glob(d + '/*.ll')):
        t = open(f).read()
        for m in re.finditer(r'^define ([^\n]*?)@"?([^"(\s]+)"?\(([^\n]*)\{\n(.*?)^\}', t, re.M | re.S):
            for c in re.finditer(r'call ([^@\n]*)@"?([^"(\s]*sqlite_sqlite\.(?:ci|put8|wasi|import)[^"(\s]*)"?\(', m[4]):
                if not re.search(r'^define [^\n]*' + re.escape(c[2]) + r'"?\(', t, re.M): print('  lost', c[2][:90], 'in', m[1].split()[0], m[2][:90], f.split('-')[-1])
    for k, v in sorted(n.items()): print('  call', *k, v)
    for k, v in sorted(links.items()): print('  define', *k, v)
    print('  not inlined:', [x for x in lost.most_common() if not x[0].startswith('x')], sum(lost.values()))
    for k, v in attrs.most_common(20): print('  attributes', k, v)
    print('  units', len(units), sorted(units.values()))
    bodies.append(mine)
a, b = bodies
same = [k for k in a if k in b and a[k][1] == b[k][1]]
print('functions', len(a), len(b), 'the same', len(same))
other = [k for k in a if k in b and a[k][1] != b[k][1]]
shown = 0
for k in sorted(other, key=lambda k: a[k][2]):
    if k[0] not in 'xf' or a[k][2] < 25: continue
    print('==', k, a[k][0], b[k][0], a[k][2], b[k][2])
    print('\n'.join(l[:210] for l in list(difflib.unified_diff(a[k][1].split('\n'), b[k][1].split('\n'), lineterm='', n=0))[:24]))
    shown += 1
    if shown == 12: break
