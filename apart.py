# apart.py DIR FUNCTION LEAST MOST IN OUT: moves large loops of large functions into functions of their own. Sizes in lines. An experiment.
import glob, re, sys
dir = sys.argv[1]
FUNCTION, LEAST, MOST, IN, OUT = map(int, sys.argv[2:7])
V = re.compile(r'\b(?:[vs]\d+(?:i32|i64|f32|f64)?|br)\b')
SET = re.compile(r'(?:let )?([vs]\d+(?:i32|i64|f32|f64)?|br)(?:: \w+)? = (?!=)(.*)$')
ASSIGNED = re.compile(r'(?:^|; |\{ )([vs]\d+(?:i32|i64|f32|f64)?|br) = ', re.M)
names = lambda t: set(V.findall(t))
key = lambda v: (v[0], int(re.search(r'\d+', v + '0')[0]), v)
sys.setrecursionlimit(100000)

class F:
    def __init__(s, lines):
        s.L = [l.strip() for l in lines]
        s.at = {}; s.real = set(); s.end = {}; s.inner = {}
    def simple(s, t):
        m = SET.match(t)
        return ('set', m[1], names(m[2])) if m else ('use', names(t))
    def inline(s, t, loop):
        out = []
        for p in t.split('; '):
            p = p.strip()
            if p in ('break', 'continue'):
                out.append((p,))
                if p == 'continue': s.real.add(loop)
            elif p.startswith('return'): out.append(('return', names(p)))
            elif p: out.append(s.simple(p))
        return out
    def parse(s, i, stop, loop):
        out = []; L = s.L
        while i <= stop:
            t = L[i]
            if t.startswith('}'): return out, i
            if t == 'while true {':
                b, j = s.parse(i + 1, stop, i)
                s.end[i] = j; s.inner.setdefault(loop, []).append(i)
                out.append(('loop', b, i)); i = j + 1; continue
            if t.startswith('match ') and t.endswith('{'):
                arms = []; i += 1
                while not L[i].startswith('}'):
                    if L[i].endswith('}'):
                        arms.append(s.inline(L[i][L[i].index('=> {') + 4:-1], loop)); i += 1; continue
                    assert L[i].endswith('=> {'), L[i]
                    b, j = s.parse(i + 1, stop, loop)
                    arms.append(b); assert L[j] == '}', L[j]; i = j + 1
                out.append(('match', names(t), arms)); i += 1; continue
            if t.startswith('if ') and t.endswith('{'):
                yes, j = s.parse(i + 1, stop, loop); no = []
                if L[j] == '} else {': no, j = s.parse(j + 1, stop, loop)
                out.append(('if', names(t), yes, no)); i = j + 1; continue
            m = re.match(r'if (.*) \{ ([^{}]*) \}$', t)
            if m: out.append(('if', names(m[1]), s.inline(m[2], loop), [])); i += 1; continue
            out += s.inline(t, loop); i += 1
        return out, i
    def live(s, b, out, brk, cont):
        for x in reversed(b):
            k = x[0]
            if k == 'set': out = (out - {x[1]}) | x[2]
            elif k == 'use': out = out | x[1]
            elif k == 'break': out = brk
            elif k == 'continue': out = cont
            elif k == 'return': out = x[1]
            elif k == 'if': out = x[1] | s.live(x[2], out, brk, cont) | s.live(x[3], out, brk, cont)
            elif k == 'match':
                r = set(x[1])
                for a in x[2]: r |= s.live(a, out, brk, cont)
                out = r
            else:
                # Starts from what the last visit found: these sets only grow. The end of the body goes back to the head, too.
                head = set(s.at.get(x[2], (set(),))[0])
                while True:
                    new = s.live(x[1], head, out, head)
                    if new <= head: break
                    head |= new; s.at[x[2]] = (set(head), out)
                s.at[x[2]] = (set(head), out); out = set(head)
        return out

count = 0
for path in sorted(glob.glob(dir + '/code_*.blood')):
    src = open(path).read().split('\n'); new = []; i = 0
    while i < len(src):
        m = re.match(r'(?:@\S+(?:\([^)]*\))? )*priv fn x(\d+)\((.*)\)(?: -> \w+)?( needs \{[^}]*\})? \{$', src[i])
        if not m: new.append(src[i]); i += 1; continue
        e = src.index('}', i); body = src[i:e + 1]; i = e + 1
        if len(body) < FUNCTION: new += body; continue
        kinds = {}; params = dict(re.findall(r'\b(p\d+): (\w+)', m[2]))
        for l in body:
            d = re.match(r' let ([vs]\w+|br)(?:: (\w+))? = (.*)$', l)
            if d: kinds[d[1]] = d[2] or params.get(d[3]) or re.search(r'(i32|i64|f32|f64)$', d[3])[1]
        f = F(body); b, _ = f.parse(1, len(body) - 2, None)
        f.live(b, set(), set(), set())
        chosen = []; todo = list(f.inner.get(None, []))
        while todo:
            a = todo.pop(); z = f.end[a]; text = '\n'.join(f.L[a:z + 1])
            if z - a + 1 < LEAST or a not in f.at: continue
            used = names(text); assigned = set(ASSIGNED.findall(text)); before, after = f.at[a]
            ins = sorted(before & used, key=key); outs = sorted(after & assigned, key=key)
            if a in f.real and z - a + 1 <= MOST and len(ins) <= IN and len(outs) <= OUT and 'return' not in text:
                chosen.append((a, z, ins, outs, sorted(used - set(ins), key=key)))
            else: todo += f.inner.get(a, [])
        attributes = []
        while new and re.match(r'@\S+(\([^)]*\))?$', new[-1]): attributes.insert(0, new.pop())
        out = []; at = 0
        for n, (a, z, ins, outs, own) in enumerate(sorted(chosen)):
            count += 1; name = f'y{m[1]}_{n}'
            print(f'{name}: lines {a + 1}-{z + 1} of {len(body)}, in {len(ins)}, out {len(outs)}', file=sys.stderr)
            ret = ', '.join(kinds[v] for v in outs)
            ret = f' -> ({ret})' if len(outs) > 1 else f' -> {ret}' if outs else ''
            new += ['@overflow(wrap)', f'@inline(never) priv fn {name}(move w: [u8], mut g: G' + ''.join(f', q{v}: {kinds[v]}' for v in ins) + f'){ret}{m[3] or ""} {{', ' let m = own(mut w)']
            new += [f' let {v}: {kinds[v]} = q{v}' for v in ins]
            new += [f' let {v}: {kinds[v]} = 0{".0" if kinds[v][0] == "f" else ""}{kinds[v]}' for v in own]
            new += body[a:z + 1] + ([' (' + ', '.join(outs) + ')'] if len(outs) > 1 else [' ' + v for v in outs]) + ['}']
            call = f'{name}(move pass(mut m), mut g' + ''.join(', ' + v for v in ins) + ')'
            out += body[at:a]
            if len(outs) > 1: out += [f'let h{n} = {call}'] + [f'{v} = h{n}.{k}' for k, v in enumerate(outs)]
            else: out += [f'{outs[0]} = {call}' if outs else call]
            at = z + 1
        new += attributes + out + body[at:]
    if count: open(path, 'w').write('\n'.join(new))
