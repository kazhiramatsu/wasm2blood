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

text = f';; Written by combined.py.\n(module\n{chr(10).join(functions)})\n\n{chr(10).join(tests)}\n'
pathlib.Path(__file__).with_suffix('.wast').write_text(text)
print(f'{len(functions)} functions, {len(tests)} tests')
