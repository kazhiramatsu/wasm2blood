# delta.py NAME=DIR...: exact instructions of each function in several versions; DIR has one, two (callgrind) and dis. Not for main.
import collections, re, sys
source = open('kinds.py').read(); scope = {}
exec(source[source.index('def counts'):source.index('one, two =')], {'collections': collections, 're': re}, scope); counts = scope['counts']
name = lambda f: re.sub(r'(_[0-9a-f]{30,})?\$[0-9a-f$]+$', '', f)
got = {}
for arg in sys.argv[1:]:
    v, d = arg.split('=', 1); one, two = counts(d + '/one'), counts(d + '/two'); n = {a: c - one[a] for a, c in two.items() if c > one[a]}
    f = None; per = collections.Counter(); entry = collections.Counter(); size = collections.Counter(); text = collections.defaultdict(list); fresh = False
    for l in open(d + '/dis'):
        m = re.match(r'([0-9a-f]+) <(.*)>:', l)
        if m: f = name(m[2]); fresh = True; continue
        m = re.match(r'\s*([0-9a-f]+):\s+(.*)', l)
        if not m: continue
        c = n.get(int(m[1], 16), 0); per[f] += c; size[f] += 1; text[f].append((c, m[1], m[2]))
        if fresh: entry[f] += c; fresh = False
    got[v] = per, entry, size, text
kinds = list(got); base, last = kinds[0], kinds[1]
print('total', {k: round(sum(got[k][0].values()) / 1e6, 2) for k in kinds}, 'calls', {k: round(sum(got[k][1].values()) / 1e6, 2) for k in kinds})
every = set().union(*(got[k][0] for k in kinds)); by = sorted(every, key=lambda f: -max(abs(got[k][0][f] - got[base][0][f]) for k in kinds))
for f in by[:30]: print(f'  {f[-40:]:40}', '  '.join(f'{k} {got[k][0][f] / 1e6:8.2f} M {got[k][1][f] / 1e3:8.1f} k size {got[k][2][f]:5}' for k in kinds))
for v in kinds:
    if v == base: continue
    print('==', v, 'against', base)
    for f in sorted(every, key=lambda f: -abs(got[v][0][f] - got[base][0][f]))[:32]:
        print(f'  {f[-40:]:40} {got[base][0][f] / 1e6:8.2f} -> {got[v][0][f] / 1e6:8.2f} M  {got[base][1][f] / 1e3:8.1f} -> {got[v][1][f] / 1e3:8.1f} k  size {got[base][2][f]:5} -> {got[v][2][f]:5}')
