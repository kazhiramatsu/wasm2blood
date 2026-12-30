#!/usr/bin/env python3
"""Writes single.wast: one instruction for each function, with the operands where a wrong choice of the operation in Blood shows.

Random modules have each of these too, but some mistakes in them only show for few operands. The answers are computed here, apart
from the converter."""
import fractions
import math
import pathlib
import struct

FLOATS = {'f32': (24, '<f', 4), 'f64': (53, '<d', 8)}
functions, tests = [], []


def signed(x, width):
    x &= (1 << width) - 1
    return x - (1 << width) if x >> width - 1 else x


def limits(width):
    """The numbers next to every change of a sign in an integer of this or a smaller width."""
    found = {0, 1, 2, 0x12345678, 0x9abcdef0f1e2d3c4 & (1 << width) - 1}
    for n in (8, 16, 32, 64):
        if n <= width:
            found |= {(1 << n - 1) - 1, 1 << n - 1, (1 << n) - 1, (1 << n) % (1 << width), (1 << width) - 1, (1 << width) - (1 << n - 1)}
    return sorted(found)


def nearest(x, bits):
    """The integer as a floating-point number with so many bits, rounded once, to the even one if there are two."""
    if x == 0:
        return 0.0
    shift = max(abs(x).bit_length() - bits, 0)
    return math.copysign(math.ldexp(round(fractions.Fraction(abs(x), 1 << shift)), shift), x)


def literal(ty, x):
    if ty == 'v128':
        return f'(v128.const i64x2 {x & (1 << 64) - 1:#x} {x >> 64:#x})'
    if ty[0] == 'i':
        return f'({ty}.const {x & (1 << int(ty[1:])) - 1:#x})'
    if math.isnan(x):
        return f'({ty}.const nan)'
    return f'({ty}.const {"-" if x < 0 else ""}inf)' if math.isinf(x) else f'({ty}.const {x.hex()})'


def add(op, inputs, output, cases):
    """An instruction, and for each case its operands and the answer."""
    name = op.replace('.', '_').replace(' ', '_')
    params = ' '.join(inputs)
    operands = ' '.join(f'(local.get {n})' for n in range(len(inputs)))
    functions.append(f'  (func (export "{name}") (param {params}) (result {output}) ({op} {operands}))')
    for *operands, answer in cases:
        given = ' '.join(literal(ty, x) for ty, x in zip(inputs, operands))
        tests.append(f'(assert_return (invoke "{name}" {given}) {literal(output, answer)})')


for width in (32, 64):
    ty, some = f'i{width}', limits(width)
    s = lambda x: signed(x, width)
    counts = [0, 1, 7, width // 2, width - 1, width, width + 1, 2 * width - 1, (1 << width) - 1]
    values = [1, 3, 1 << width - 1, 0x9abcdef0f1e2d3c4 & (1 << width) - 1]
    mask = (1 << width) - 1
    for name, answer in {
        'shl': lambda x, n: x << n, 'shr_u': lambda x, n: x >> n, 'shr_s': lambda x, n: s(x) >> n,
        'rotl': lambda x, n: x << n | x >> width - n, 'rotr': lambda x, n: x >> n | x << width - n,
    }.items():
        add(f'{ty}.{name}', [ty, ty], ty, [(x, n, answer(x, n % width)) for x in values for n in counts])
    numbers = [0, 1, 7, mask, mask - 6, 1 << width - 1, (1 << width - 1) - 1]
    pairs = [(x, y) for x in numbers for y in numbers]
    towards_zero = lambda x, y: abs(x) // abs(y) * (1 if (x < 0) == (y < 0) else -1)
    for name, answer in {
        'div_u': lambda x, y: x // y, 'rem_u': lambda x, y: x % y,
        'div_s': lambda x, y: towards_zero(s(x), s(y)), 'rem_s': lambda x, y: s(x) - s(y) * towards_zero(s(x), s(y)),
    }.items():
        add(f'{ty}.{name}', [ty, ty], ty, [(x, y, answer(x, y)) for x, y in pairs if y and not (name == 'div_s' and x == 1 << width - 1 and y == mask)])
    for name, less in {'lt': lambda x, y: x < y, 'gt': lambda x, y: x > y, 'le': lambda x, y: x <= y, 'ge': lambda x, y: x >= y}.items():
        add(f'{ty}.{name}_u', [ty, ty], 'i32', [(x, y, less(x, y)) for x, y in pairs])
        add(f'{ty}.{name}_s', [ty, ty], 'i32', [(x, y, less(s(x), s(y))) for x, y in pairs])
    add(f'{ty}.clz', [ty], ty, [(x, width - x.bit_length()) for x in some])
    add(f'{ty}.ctz', [ty], ty, [(x, (x & -x).bit_length() - 1 if x else width) for x in some])
    add(f'{ty}.popcnt', [ty], ty, [(x, bin(x).count('1')) for x in some])
    for part in (8, 16, 32):
        if part < width:
            add(f'{ty}.extend{part}_s', [ty], ty, [(x, signed(x, part)) for x in some])
    for real, (bits, _, _) in FLOATS.items():
        # Halfway between two numbers of this kind, and next to that.
        ties = [(1 << width - 1) + k * (1 << width - 1 - bits) + d for k in (1, 3) for d in (-1, 0, 1)] if bits < width - 1 else []
        add(f'{real}.convert_{ty}_u', [ty], real, [(x, nearest(x, bits)) for x in some + ties])
        add(f'{real}.convert_{ty}_s', [ty], real, [(x, nearest(s(x), bits)) for x in some + ties + [n >> 1 for n in ties]])
        wide = [0.0, -0.0, 0.9, -0.9, 1.5, -1.5, math.nan, math.inf, -math.inf]
        for power in (31, 32, 63, 64):
            below = 2.0 ** power - 2.0 ** (power - bits)
            wide += [below, 2.0 ** power, -below, -2.0 ** power, -2.0 ** power - 2.0 ** (power + 1 - bits)]
        clip = lambda x, low, high: 0 if math.isnan(x) else low if x < low else high if x > high else int(x)
        wide = [struct.unpack(FLOATS[real][1], struct.pack(FLOATS[real][1], x))[0] for x in wide]
        for sign, low, high in (('u', 0, mask), ('s', -(1 << width - 1), (1 << width - 1) - 1)):
            add(f'{ty}.trunc_sat_{real}_{sign}', [real], ty, [(x, clip(x, low, high)) for x in wide])
            add(f'{ty}.trunc_{real}_{sign}', [real], ty, [(x, int(x)) for x in wide if math.isfinite(x) and low <= int(x) <= high])
add('i32.wrap_i64', ['i64'], 'i32', [(x, x) for x in limits(64)])
add('i64.extend_i32_u', ['i32'], 'i64', [(x, x) for x in limits(32)])
add('i64.extend_i32_s', ['i32'], 'i64', [(x, signed(x, 32)) for x in limits(32)])

for real, (bits, _, _) in FLOATS.items():
    halves = [s * x for s in (1.0, -1.0) for x in (0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.5, 3.5, 2.0 ** (bits - 2) + 0.5, 2.0 ** (bits - 1) + 1, 2.0 ** bits)]
    for name, answer in {'nearest': round, 'floor': math.floor, 'ceil': math.ceil, 'trunc': int}.items():
        add(f'{real}.{name}', [real], real, [(x, math.copysign(float(answer(x)), x)) for x in halves])

# What makes a number of a vector: of each lane alone, of all but that one, and of some more, with every kind of sign and zero.
for lanes in (16, 8, 4, 2):
    width = 128 // lanes
    shape, one, high = f'i{width}x{lanes}', sum(1 << width * n for n in range(lanes)), 1 << width - 1
    masks = [0, (1 << lanes) - 1] + [1 << n for n in range(lanes)] + [(1 << lanes) - 1 - (1 << n) for n in range(lanes)] + [0x9a35 & (1 << lanes) - 1]
    pick = lambda mask, yes, no: sum((yes if mask >> n & 1 else no) << width * n for n in range(lanes))
    vectors = sorted({pick(m, yes, no) for m in masks for yes, no in ((high, 0), (2 * high - 1, high - 1), (0, 1), (high, 1), (0, high))})
    split = lambda x: [x >> width * n & 2 * high - 1 for n in range(lanes)]
    add(f'{shape}.bitmask', ['v128'], 'i32', [(x, sum((lane >= high) << n for n, lane in enumerate(split(x)))) for x in vectors])
    add(f'{shape}.all_true', ['v128'], 'i32', [(x, all(split(x))) for x in vectors])
    if lanes == 16:
        add('v128.any_true', ['v128'], 'i32', [(x, x != 0) for x in vectors])
    ramp = sum((high * (n % 3 != 0) + 17 * n + 1) % (2 * high) << width * n for n in range(lanes))
    for sign in ('_s', '_u') if width < 32 else ('',):
        for n in range(lanes):
            name = f'{shape}.extract_lane{sign} {n}'
            add(name, ['v128'], f'i{max(width, 32)}', [(x, signed(split(x)[n], width if sign == '_s' else 129)) for x in (ramp, ramp ^ 2 * one - 1 & (1 << 128) - 1)])

# Loads of some bytes, whose highest bits differ, and stores that must leave their neighbors alone.
data = bytes([0x80, 0x7f, 0xff, 0x01, 0xfe, 0x80, 0x00, 0x91, 0x7e, 0xf5, 0x83, 0x12, 0xd4, 0xb6, 0x6c, 0xe8] + [0x5a, 0xa5] * 8)
functions.append('  (memory 1)\n  (data (i32.const 0) "' + ''.join(f'\\{b:02x}' for b in data) + '")')
for width in (32, 64):
    ty = f'i{width}'
    for size in (8, 16, 32, 64):
        if size > width:
            continue
        part = str(size) if size < width else ''
        for sign in ('_s', '_u') if part else ('',):
            name = f'{ty}.load{part}{sign}'
            read = lambda at: signed(int.from_bytes(data[at:at + size // 8], 'little'), size if sign == '_s' else 65)
            functions.append(f'  (func (export "{ty}_load{part}{sign}") (param i32) (result {ty}) ({name} offset=3 (local.get 0)))')
            tests += [f'(assert_return (invoke "{ty}_load{part}{sign}" {literal("i32", at)}) {literal(ty, read(at + 3))})' for at in range(16)]
        functions.append(f'  (func (export "{ty}_store{part}") (param i32 {ty}) (result i64)\n'
                         f'    (i64.store offset=64 (local.get 0) (i64.const -1))\n'
                         f'    ({ty}.store{part} offset=64 (local.get 0) (local.get 1))\n    (i64.load offset=64 (local.get 0)))')
        kept = ((1 << 64) - 1) >> size << size
        tests += [f'(assert_return (invoke "{ty}_store{part}" {literal("i32", at)} {literal(ty, x)}) {literal("i64", kept | x & (1 << size) - 1)})'
                  for at, x in enumerate(limits(width))]

text = ';; Written by single.py.\n\n(module\n' + '\n'.join(functions) + '\n)\n\n' + '\n'.join(tests) + '\n'
pathlib.Path(__file__).with_suffix('.wast').write_text(text)
