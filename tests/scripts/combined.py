#!/usr/bin/env python3
"""Writes combined.wast: what the converter writes as one call for several instructions of SIMD, and what only looks like it.

The official tests have each instruction alone. The answers are computed here, apart from the converter."""
import pathlib
import random

pick = random.Random(7)
functions, tests = [], []


def signed(x, bits):
    x %= 1 << bits
    return x - (1 << bits) if x >> bits - 1 else x


def vector(shape, lanes):
    bits = 128 // len(lanes)
    return f'(v128.const {shape} {" ".join(str(signed(x, bits)) for x in lanes)})'


def function(name, result, body, params='(param $a v128) (param $b v128)'):
    functions.append(f'  (func (export "{name}") {params} (result {result})\n    {body})')


def test(name, arguments, answer):
    tests.append(f'(assert_return (invoke "{name}" {" ".join(arguments)}) {answer})')


def extended(bytes_, half, sign):
    part = bytes_[8:] if half == 'high' else bytes_[:8]
    return [signed(x, 8) for x in part] if sign == 's' else part


def pairs(lanes):
    return [lanes[n] + lanes[n + 1] for n in range(0, len(lanes), 2)]


def some_bytes():
    return [pick.randrange(256) for _ in range(16)]


least, most, ones, zeros = [128] * 16, [127] * 16, [255] * 16, [0] * 16
extremes = [least, most, ones, zeros]
inputs = [(a, b) for n, a in enumerate(extremes) for b in extremes[n:]]
inputs += [(list(range(16)), [128, 127] * 8), ([128, 127] * 8, list(range(16)))] + [(some_bytes(), some_bytes()) for _ in range(6)]


def each(name, answer):
    for a, b in inputs:
        test(name, [vector('i8x16', a), vector('i8x16', b)], vector('i32x4', answer(a, b)))


# Sums of two products of bytes.
def dot(first, second):
    def answer(a, b):
        return pairs([x * y for x, y in zip(extended(a, *first), extended(b, *second))])
    return answer


def products(sign, sum_sign):
    def answer(a, b):
        all_ = [x * y for x, y in zip(extended(a, *sign), extended(b, *sign))]
        return pairs([signed(x, 16) if sum_sign == 's' else x % 65536 for x in all_])
    return answer


KINDS = [(half, sign) for half in ('low', 'high') for sign in 'su']
for first, second in [(k, k) for k in KINDS] + [(('low', 's'), ('high', 's')), (('low', 's'), ('low', 'u'))]:
    name = '_'.join(('dot', *first, *second))
    a, b = (f'(i16x8.extend_{h}_i8x16_{s} (local.get ${v}))' for (h, s), v in ((first, 'a'), (second, 'b')))
    function(name, 'v128', f'(i32x4.dot_i16x8_s {a} {b})')
    each(name, dot(first, second))
for (half, sign), sum_sign in [(k, k[1]) for k in KINDS] + [(('low', 's'), 'u'), (('low', 'u'), 's')]:
    name = f'products_{half}_{sign}_{sum_sign}'
    function(name, 'v128', f'(i32x4.extadd_pairwise_i16x8_{sum_sign} (i16x8.extmul_{half}_i8x16_{sign} (local.get $a) (local.get $b)))')
    each(name, products((half, sign), sum_sign))

# Sums of four bytes.
for sign in 'su':
    for sum_sign in 'su':
        name = f'sums_{sign}_{sum_sign}'
        function(name, 'v128', f'(i32x4.extadd_pairwise_i16x8_{sum_sign} (i16x8.extadd_pairwise_i8x16_{sign} (local.get $a)))', '(param $a v128)')
        for a in extremes + [b for b, _ in inputs[-8:]]:
            half = pairs([signed(x, 8) if sign == 's' else x for x in a])
            half = [signed(x, 16) if sum_sign == 's' else x % 65536 for x in half]
            test(name, [vector('i8x16', a)], vector('i32x4', pairs(half)))

# Whether both halves of a vector are 0.
def lane(n, v): return f'(i64x2.extract_lane {n} (local.get ${v}))'
def either(first, second): return f'(i64.or {lane(*first)} {lane(*second)})'


for name, body, used in [
    ('zero', f"(i64.eqz {either((0, 'a'), (1, 'a'))})", lambda a, b: [a[0], a[1]]),
    ('zero_turned', f"(i64.eqz {either((1, 'a'), (0, 'a'))})", lambda a, b: [a[0], a[1]]),
    ('not_zero', f"(i64.ne {either((0, 'a'), (1, 'a'))} (i64.const 0))", lambda a, b: [a[0], a[1]]),
    ('zero_twice', f"(i64.eqz {either((1, 'a'), (1, 'a'))})", lambda a, b: [a[1]]),
    ('zero_of_two', f"(i64.eqz {either((0, 'a'), (1, 'b'))})", lambda a, b: [a[0], b[1]]),
]:
    function(name, 'i32', body)
    for a in [(0, 0), (1 << 63, 0), (0, 1), (1 << 63, 1)]:
        for b in [(1, 0), (1, 1)]:
            answer = any(used(a, b)) if name == 'not_zero' else not any(used(a, b))
            test(name, [vector('i64x2', a), vector('i64x2', b)], f'(i32.const {int(answer)})')

# Lanes turned to the left, by whole bytes and otherwise, and what is no rotation.
def turned(name, body, shape, answer):
    function(name, 'v128', body, '(param $a v128) (param $b v128)')
    count = int(shape[-1]) if shape != 'i8x16' else 16
    for _ in range(2):
        a, b = ([pick.randrange(1 << 128 // count) for _ in range(count)] for _ in range(2))
        test(name, [vector(shape, a), vector(shape, b)], vector(shape, [answer(x, y) for x, y in zip(a, b)]))


for bits in (16, 32, 64):
    shape = f'i{bits}x{128 // bits}'
    def shift(how, v, by): return f'({shape}.{how} (local.get ${v}) (i32.const {by}))'
    for by in [*range(8, bits, 8), 1, bits // 2 + 4]:
        left, right = shift('shl', 'a', by), shift('shr_u', 'a', bits - by)
        for order, body in (('', f'{left} {right}'), ('_turned', f'{right} {left}')):
            turned(f'rotate_{shape}_{by}{order}', f'(v128.or {body})', shape, lambda x, y: x << by | x >> bits - by)
    half = bits // 2
    for name, right, answer in [
        ('other', shift('shr_u', 'b', half), lambda x, y: x << half | y >> half),
        ('signed', shift('shr_s', 'a', half), lambda x, y: x << half | signed(x, bits) >> half),
        ('less', shift('shr_u', 'a', half - 1), lambda x, y: x << half | x >> half - 1),
        ('far', shift('shr_u', 'a', half + bits), lambda x, y: x << half | x >> half),
        ('same', shift('shl', 'a', half), lambda x, y: x << half),
    ]:
        turned(f'rotate_{shape}_{name}', f"(v128.or {shift('shl', 'a', half)} {right})", shape, answer)

# The same in a loop, with every other amount, and with more amounts than get a variable of their own.
for bits in (16, 32, 64):
    shape, mask = f'i{bits}x{128 // bits}', (1 << bits) - 1
    amounts = [by for by in range(1, bits) if by % 8]
    for name, some in [*((f'loop_{shape}_{by}', [by]) for by in amounts), (f'loop_{shape}_many', amounts[:20])]:
        steps = ' '.join(f'(local.set $a (i32x4.add (local.get $b) (v128.or ({shape}.shl (local.get $a) (i32.const {by})) ({shape}.shr_u (local.get $a) (i32.const {bits - by})))))'
                         for by in some)
        function(name, 'v128', f'(loop $l {steps} (br_if $l (local.tee $n (i32.sub (local.get $n) (i32.const 1))))) (local.get $a)',
                 '(param $a v128) (param $b v128) (param $n i32)')
        now, b = ([pick.randrange(1 << 32) for _ in range(4)] for _ in range(2))
        rounds, start = pick.randrange(2, 6), now
        for by in some * rounds:
            whole = sum(x << 32 * n for n, x in enumerate(now))
            lanes = [whole >> bits * n & mask for n in range(128 // bits)]
            whole = sum(((x << by | x >> bits - by) & mask) << bits * n for n, x in enumerate(lanes))
            now = [((whole >> 32 * n) + y) % (1 << 32) for n, y in enumerate(b)]
        test(name, [vector('i32x4', start), vector('i32x4', b), f'(i32.const {rounds})'], vector('i32x4', now))

# `xor` with a comparison, on either side.
for count in (16, 8, 4, 2):
    shape, bits = f'i{128 // count}x{count}', 128 // count
    for name, body in [
        (f'xor_ne_{shape}', f'(v128.xor (local.get $x) ({shape}.ne (local.get $a) (local.get $b)))'),
        (f'ne_xor_{shape}', f'(v128.xor ({shape}.ne (local.get $a) (local.get $b)) (local.get $x))'),
    ]:
        function(name, 'v128', body, '(param $x v128) (param $a v128) (param $b v128)')
        for _ in range(4):
            x, a = ([pick.randrange(1 << bits) for _ in range(count)] for _ in range(2))
            # Equal, or another one in any bit, also those of one byte only.
            b = [y ^ pick.choice([0, 1 << pick.randrange(bits)]) for y in a]
            answer = [z ^ (0 if y == w else (1 << bits) - 1) for z, y, w in zip(x, a, b)]
            test(name, [vector(shape, v) for v in (x, a, b)], vector(shape, answer))

# Walking through memory with many steps for each round of a loop, forwards and backwards at once.
walk = ' '.join('(i32.store8 (local.get $p) (i32.add (i32.load8_u (local.get $p)) (local.get $n))) (local.set $p (i32.add (local.get $p) (local.get $s))) '
                '(local.set $q (i32.add (local.get $t) (local.get $q)))' for _ in range(6))
function('walk', 'i32', f"""(local $q i32)
    (loop {walk} (local.set $t (i32.xor (local.get $t) (i32.const 5))) (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (i32.add (i32.mul (local.get $p) (i32.const 1000)) (i32.add (local.get $q) (i32.load8_u (i32.const 21))))""",
    '(param $p i32) (param $s i32) (param $t i32) (param $n i32)')
functions.append('  (memory 1)')
memory = bytearray(65536)
for p, s, t, n in [(0, 1, 3, 1), (0, 3, 1, 9), (900, -7, 2, 20), (21, 0, 0, 2)]:
    arguments, q = [f'(i32.const {x})' for x in (p, s, t, n)], 0
    for left in range(n, 0, -1):
        for _ in range(6):
            memory[p] = (memory[p] + left) % 256
            p, q = p + s, q + t
        t ^= 5
    test('walk', arguments, f'(i32.const {p * 1000 + q + memory[21]})')

# A decoder: on by a constant and by what it has just read.
function('advance', 'i32', """(local $p i32)
    (loop
      (local.set $p (i32.add (i32.add (local.get $k) (i32.add (local.get $p) (i32.const 3))) (i32.load8_u (local.get $p))))
      (local.set $p (i32.add (i32.load8_u (local.get $p)) (i32.add (i32.add (local.get $p) (i32.const 5)) (local.get $k))))
      (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (local.get $p)""", '(param $k i32) (param $n i32)')
functions.append('  (data (i32.const 30000) "\\03\\80\\ff\\11\\07\\00\\2a\\63")')
memory[30000:30008] = bytes([3, 128, 255, 17, 7, 0, 42, 99])
for k, n in [(0, 1), (2, 9), (14994, 1), (14995, 1), (14997, 2)]:
    p = 0
    for _ in range(n):
        p = k + p + 3 + memory[p]
        p = memory[p] + p + 5 + k
    test('advance', [f'(i32.const {k})', f'(i32.const {n})'], f'(i32.const {p})')

# Products of 64-bit lanes that lead to the next one. Such locals are kept as two numbers.
mask64 = (1 << 64) - 1
C, D = (0x9E3779B97F4A7C15, 0xD6E8FEB86659FD93), (0xBF58476D1CE4E5B9, 0x94D049BB133111EB)
def const64(v): return f'(v128.const i64x2 {signed(v[0], 64)} {signed(v[1], 64)})'
def by(op, a, b): return f'({op} {a} {b})'
def lanewise(f): return lambda *v: tuple(f(*x) & mask64 for x in zip(*v))


X, Y, K = '(local.get $x)', '(local.get $y)', '(local.get $k)'
multiply, add64 = lanewise(lambda a, b: a * b), lanewise(lambda a, b: a + b)
def swap(v): return (v[1], v[0])


# What a round assigns to x and y, and the same in Python.
MIXERS = {
    'xorshift': ([('x', by('i64x2.mul', by('v128.xor', X, f'(i64x2.shr_u {X} (i32.const 30))'), const64(C)))],
                 lambda x, y, k: (multiply(lanewise(lambda a: a ^ a >> 30)(x), C), y)),
    'signed': ([('x', by('i64x2.mul', by('i64x2.add', f'(i64x2.shr_s {X} (i32.const 97))', K), by('v128.or', X, const64((1, 1)))))],
               lambda x, y, k: (multiply(add64(lanewise(lambda a: signed(a, 64) >> 33)(x), k), lanewise(lambda a: a | 1)(x)), y)),
    'left': ([('x', by('i64x2.sub', by('i64x2.mul', X, K), f'(i64x2.shl {X} (i32.const 5))'))],
             lambda x, y, k: (lanewise(lambda a, b: a * b - (a << 5))(x, k), y)),
    'logic': ([('x', by('v128.andnot', by('i64x2.mul', X, const64(D)), f'(v128.and (v128.not {X}) {K})'))],
              lambda x, y, k: (lanewise(lambda a, b, d: a * d & ~(~a & b))(x, k, D), y)),
    'two': ([('x', by('i64x2.mul', Y, const64(C))), ('y', by('v128.xor', X, by('i64x2.add', Y, K)))],
            lambda x, y, k: (lambda z: (z, lanewise(lambda a, b, c: a ^ (b + c))(z, y, k)))(multiply(y, C))),
    'loaded': ([('x', by('i64x2.mul', by('v128.xor', X, '(v128.load offset=29992 (i32.shl (local.get $n) (i32.const 3)))'), K)),
                ('store', '(v128.store offset=40 (i32.mul (local.get $n) (i32.const 16)) (local.get $x))'),
                ('y', by('i64x2.add', Y, '(v128.load offset=40 (i32.mul (local.get $n) (i32.const 16)))'))], None),
    'splat': ([('x', by('i64x2.mul', by('i64x2.add', X, '(i64x2.splat (i64.const -3))'), K))], lambda x, y, k: (lanewise(lambda a, b: (a - 3) * b)(x, k), y)),
    # These mix the halves, so they have to stay as they are.
    'mixed': ([('x', by('i64x2.mul', X, K)), ('x', f'(i8x16.shuffle 8 9 10 11 12 13 14 15 0 1 2 3 4 5 6 7 {X} {X})')],
              lambda x, y, k: (swap(multiply(x, k)), y)),
    'carried': ([('y', by('i64x2.mul', X, K)), ('x', f'(i32x4.add {Y} {X})')],
                lambda x, y, k: (lambda z: (tuple(((a & 0xffffffff) + (b & 0xffffffff) & 0xffffffff) | ((a >> 32) + (b >> 32) & 0xffffffff) << 32
                                                  for a, b in zip(z, x)), z))(multiply(x, k))),
}
for name, (sets, step) in MIXERS.items():
    body = ' '.join(value if to == 'store' else f'(local.set ${to} {value})' for to, value in sets)
    function(f'mix_{name}', 'v128', f"""(local $x v128) (local $y v128)
    (local.set $x (local.get $s)) (local.set $y (v128.const i64x2 5 -7))
    (loop {body} (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    (i32x4.add (i8x16.shuffle 4 5 6 7 0 1 2 3 12 13 14 15 8 9 10 11 {X} {X}) {Y})""", '(param $s v128) (param $k v128) (param $n i32)')
    for rounds in (1, 2, 5):
        s, k = (tuple(pick.randrange(1 << 64) for _ in range(2)) for _ in range(2))
        x, y = s, (5, -7 & mask64)
        for n in range(rounds, 0, -1):
            if step:
                x, y = step(x, y, k)
            else:
                at = 29992 + 8 * n
                read = tuple(int.from_bytes(memory[at + 8 * i:at + 8 * i + 8], 'little') for i in range(2))
                x = multiply(lanewise(lambda a, b: a ^ b)(x, read), k)
                for i in range(2): memory[40 + 16 * n + 8 * i:48 + 16 * n + 8 * i] = x[i].to_bytes(8, 'little')
                y = add64(y, x)
        words = [x[i // 2] >> 32 * (1 - i % 2) & 0xffffffff for i in range(4)]
        other = [y[i // 2] >> 32 * (i % 2) & 0xffffffff for i in range(4)]
        test(f'mix_{name}', [const64(s), const64(k), f'(i32.const {rounds})'], vector('i32x4', [a + b for a, b in zip(words, other)]))

# Sums of products of signed and unsigned lanes, which are added up apart from the rest.
def products_of(a, b, bits, half, sign):
    count = 128 // bits
    part = slice(count // 2, None) if half == 'high' else slice(count // 2)
    x, y = ([v >> bits * i & (1 << bits) - 1 for v in [int.from_bytes(bytes(w), 'little')] for i in range(count)][part] for w in (a, b))
    return [signed(p, bits) * signed(q, bits) if sign == 's' else p * q for p, q in zip(x, y)]


for bits in (8, 16, 32):
    narrow_, wide_ = f'i{bits}x{128 // bits}', f'i{2 * bits}x{64 // bits}'
    for name, parts, before in [
        ('both', 'low_s high_s low_u high_u', 1), ('turned', 'high_u low_s', 0), ('nested', 'low_u low_s high_u', 2), ('signed', 'low_s high_s', 1),
        ('long', 'low_s high_s low_u high_u low_s high_u high_s low_u low_u', 1),
    ]:
        kinds = [k.split('_') for k in parts.split()]
        terms = [f'({wide_}.extmul_{h}_{narrow_}_{s} (local.get $a) (local.get $b))' for h, s in kinds]
        terms.insert(before, X)
        whole_ = terms[0]
        for t in terms[1:]: whole_ = by(f'{wide_}.add', t, whole_) if name == 'turned' else by(f'{wide_}.add', whole_, t)
        if name == 'nested': whole_ = by(f'{wide_}.add', by(f'{wide_}.add', terms[0], terms[1]), by(f'{wide_}.add', terms[2], terms[3]))
        function(f'add_{wide_}_{name}', 'v128', f"""(local $x v128)
    (loop (local.set $x {whole_}) (local.set $a (v128.xor (local.get $a) {X}))
      (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    {X}""", '(param $a v128) (param $b v128) (param $n i32)')
        for rounds in (1, 3):
            a, b = some_bytes(), some_bytes()
            x, now = [0] * (64 // bits), a
            for _ in range(rounds):
                for h, s in kinds: x = [(p + q) % (1 << 2 * bits) for p, q in zip(x, products_of(now, b, bits, h, s))]
                now = [p ^ q for p, q in zip(now, b''.join(p.to_bytes(bits // 4, 'little') for p in x))]
            test(f'add_{wide_}_{name}', [vector('i8x16', a), vector('i8x16', b), f'(i32.const {rounds})'], vector(wide_, x))

# Sums of lanes, some of them from the round before.
LANES = {'i8x16.extract_lane_s': (8, True), 'i8x16.extract_lane_u': (8, False), 'i16x8.extract_lane_s': (16, True), 'i16x8.extract_lane_u': (16, False),
         'i32x4.extract_lane': (32, True)}
for name, terms in {
    'usual': 'i16x8.extract_lane_u 2 x, i8x16.extract_lane_s 3 x, i32x4.extract_lane 1 a, i8x16.extract_lane_u 7 a, i16x8.extract_lane_s 5 y',
    'last': 'i8x16.extract_lane_u 15 y, i8x16.extract_lane_s 15 a, i16x8.extract_lane_u 7 x',
    'old': 'i32x4.extract_lane 3 x, i32x4.extract_lane 2 x, i32x4.extract_lane 0 b', 'new': 'i32x4.extract_lane 3 a, i16x8.extract_lane_s 0 y, i8x16.extract_lane_s 0 a',
    'one': 'i32x4.extract_lane 0 x, i32x4.extract_lane 1 x, i32x4.extract_lane 2 a',
    'long': ', '.join(f'i8x16.extract_lane_s {i} {"xay"[i % 3]}' for i in range(10)),
}.items():
    lanes_ = [t.split() for t in terms.split(', ')]
    total = None
    for op, lane, of in lanes_:
        term = f'({op} {lane} (local.get ${of}))'
        total = by('i32.add', total, term) if total else term
    function(f'sum_{name}', 'v128', f"""(local $x v128) (local $y v128)
    (loop (local.set $a (i8x16.add (local.get $a) (local.get $b))) (local.set $y (v128.xor (local.get $a) {X}))
      (local.set $x (i32x4.replace_lane 0 (i8x16.add {X} (local.get $a)) {total})) (br_if 0 (local.tee $n (i32.sub (local.get $n) (i32.const 1)))))
    {X}""", '(param $a v128) (param $b v128) (param $n i32)')
    for rounds in (1, 2, 4):
        a, b = some_bytes(), some_bytes()
        now = {'a': a, 'b': b, 'x': [0] * 16}
        for _ in range(rounds):
            now['a'] = [(p + q) % 256 for p, q in zip(now['a'], b)]
            now['y'] = [p ^ q for p, q in zip(now['a'], now['x'])]
            total = 0
            for op, lane, of in lanes_:
                bits, sign = LANES[op]
                at = int(lane) * bits // 8
                total += int.from_bytes(bytes(now[of][at:at + bits // 8]), 'little', signed=sign)
            now['x'] = list((total % (1 << 32)).to_bytes(4, 'little')) + [(p + q) % 256 for p, q in zip(now['x'], now['a'])][4:]
        test(f'sum_{name}', [vector('i8x16', a), vector('i8x16', b), f'(i32.const {rounds})'], vector('i8x16', now['x']))

# Shuffles, alone and one after another.
def shuffled(mask, a, b): return [(a + b)[i] for i in mask]


MASKS = {
    'first': list(range(16)), 'second': list(range(16, 32)), 'turned': [31 - i for i in range(16)], 'only_second': [16 + (5 * i) % 16 for i in range(16)],
    'only_first': [(3 * i + 1) % 16 for i in range(16)], 'splat': [23] * 16, 'low': [i // 2 + 16 * (i % 2) for i in range(16)],
    'high': [8 + i // 4 * 2 + i % 2 + 16 * (i // 2 % 2) for i in range(16)], 'words': [4, 5, 6, 7, 20, 21, 22, 23, 12, 13, 14, 15, 28, 29, 30, 31],
    'one_other': list(range(9)) + [16] + list(range(10, 16)),
}
for n in range(6): MASKS[f'random{n}'] = [pick.randrange(32) for _ in range(16)]
for (name, mask), then in zip(MASKS.items(), list(MASKS.values())[::-1]):
    one = f'(i8x16.shuffle {" ".join(map(str, mask))} (local.get $a) (local.get $b))'
    function(f'shuffle_{name}', 'v128', one)
    function(f'shuffle_{name}_then', 'v128', f'(i8x16.shuffle {" ".join(map(str, then))} {one} (i16x8.shr_u {one} (i32.const 3)))')
    a, b = some_bytes(), some_bytes()
    c = shuffled(mask, a, b)
    d = [x for k in range(0, 16, 2) for x in ((c[k] | c[k + 1] << 8) >> 3).to_bytes(2, 'little')]
    test(f'shuffle_{name}', [vector('i8x16', a), vector('i8x16', b)], vector('i8x16', c))
    test(f'shuffle_{name}_then', [vector('i8x16', a), vector('i8x16', b)], vector('i8x16', shuffled(then, c, d)))

text = f';; Written by combined.py.\n(module\n{chr(10).join(functions)})\n\n{chr(10).join(tests)}\n'
pathlib.Path(__file__).with_suffix('.wast').write_text(text)
print(f'{len(functions)} functions, {len(tests)} tests')
