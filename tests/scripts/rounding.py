#!/usr/bin/env python3
"""Writes rounding.wast: rounded products of lanes, and numbers cut off to integers, close to where the result changes.

`--x64` puts these together from several instructions. The answers are computed here, apart from the converter."""
import math
import pathlib
import struct

NUMBERS = [0, 1, 2, 3, 127, 128, 129, 16383, 16384, 16385, 21845, 32766, 32767]
functions, tests = [], []


def lanes(shape, values):
    return f'(v128.const {shape} {" ".join(str(v) for v in values)})'


def product(a, b):
    return min(a * b + 0x4000 >> 15, 32767)


pairs = [(x, y) for a in NUMBERS for b in NUMBERS for x, y in ((a, b), (-a, b), (-a - 1, -b - 1))]
pairs.sort(key=lambda p: (p[0] * 7919 + p[1] * 104729) % 1009)
pairs += pairs[:-len(pairs) % 8]
for name, op in (('product', 'i16x8.q15mulr_sat_s'), ('relaxed', 'i16x8.relaxed_q15mulr_s')):
    functions.append(f'  (func (export "{name}") (param v128 v128) (result v128) ({op} (local.get 0) (local.get 1)))')
    for n in range(0, len(pairs), 8):
        group = pairs[n:n + 8]
        # With both as small as possible, the relaxed one may give another result.
        if name == 'relaxed' and (-32768, -32768) in group:
            continue
        a, b = (lanes('i16x8', [p[k] for p in group]) for k in (0, 1))
        tests.append(f'(assert_return (invoke "{name}" {a} {b}) {lanes("i16x8", [product(*p) for p in group])})')


def integer(x, low, high):
    return 0 if math.isnan(x) else low if x <= low else high if x >= high else math.trunc(x)


def near(x):
    n = struct.unpack('<q', struct.pack('<d', x))[0]
    return [struct.unpack('<d', struct.pack('<q', n + d))[0] for d in (-1, 0, 1)]


values = [x for v in (0.5, 1.0, 1.5, 2.5, 2.0 ** 31 - 1, 2.0 ** 31 - 0.5, 2.0 ** 31, 2.0 ** 32 - 1, 2.0 ** 32 - 0.5, 2.0 ** 32, 2.0 ** 52, 2.0 ** 53, 1e300) for x in near(v)]
values += [0.0, 5e-324, 1e-310, 0.9999, 1234567.75, 2147483646.99, 4294967294.99]
values = [s * v for v in values for s in (1, -1)]
for name, op, low, high in (('signed', 'i32x4.trunc_sat_f64x2_s_zero', -2 ** 31, 2 ** 31 - 1), ('unsigned', 'i32x4.trunc_sat_f64x2_u_zero', 0, 2 ** 32 - 1)):
    functions.append(f'  (func (export "{name}") (param v128) (result v128) ({op} (local.get 0)))')
    for n in range(0, len(values), 2):
        pair = values[n:n + 2]
        tests.append(f'(assert_return (invoke "{name}" (v128.const f64x2 {" ".join(v.hex() for v in pair)})) {lanes("i32x4", [integer(v, low, high) for v in pair] + [0, 0])})')

text = ';; Written by rounding.py.\n\n(module\n' + '\n'.join(functions) + '\n)\n\n' + '\n'.join(tests) + '\n'
(pathlib.Path(__file__).parent / 'rounding.wast').write_text(text)
