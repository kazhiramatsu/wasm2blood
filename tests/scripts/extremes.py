#!/usr/bin/env python3
"""Writes extremes.wast: the larger or smaller of a number and a constant, in all the ways to choose one of them.

LLVM has an instruction for ARM that nearly does this, but not for zeros of different signs and signaling NaNs. The answers are
computed here, apart from the converter."""
import pathlib
import struct

WIDTHS = {'f32': (32, '<f', 23), 'f64': (64, '<d', 52)}
COMPARE = {'lt': lambda x, y: x < y, 'gt': lambda x, y: x > y, 'le': lambda x, y: x <= y, 'ge': lambda x, y: x >= y}
functions, tests = [], []


def bits(ty, number):
    width, form, _ = WIDTHS[ty]
    return int.from_bytes(struct.pack(form, number), 'little')


def special(ty):
    """All zeros, infinities and NaNs of both kinds, and the numbers next to some of them."""
    width, _, fraction = WIDTHS[ty]
    infinity = bits(ty, float('inf'))
    signs = [0, 1 << width - 1]
    one = bits(ty, 1.0)
    return [s | n for s in signs for n in (0, 1, one - 1, one, one + 1, infinity - 1, infinity, infinity + 1, infinity | 1 << fraction - 1)]


def constants(ty):
    top = 1 << WIDTHS[ty][0] - 1
    infinity = bits(ty, float('inf'))
    return [0, top, bits(ty, 1.0), bits(ty, -1.0), infinity, top | infinity, infinity + 1]


def compare(ty, name, x, y):
    width, form, _ = WIDTHS[ty]
    a, b = (struct.unpack(form, n.to_bytes(width // 8, 'little'))[0] for n in (x, y))
    return COMPARE[name](a, b)


def vector(ty, lanes):
    shape = 'i32x4' if ty == 'f32' else 'i64x2'
    return f'(v128.const {shape} {" ".join(hex(n) for n in lanes)})'


def groups(ty):
    all_, count = special(ty), 128 // WIDTHS[ty][0]
    all_ += all_[:-len(all_) % count]
    return [all_[n:n + count] for n in range(0, len(all_), count)]


def literal(ty, n):
    width, form, fraction = WIDTHS[ty]
    sign, size = '-' if n >> width - 1 else '', n & (1 << width - 1) - 1
    infinity = bits(ty, float('inf'))
    if size > infinity:
        return f'({ty}.const {sign}nan:{size - infinity:#x})'
    return f'({ty}.const {sign}inf)' if size == infinity else f'({ty}.const {struct.unpack(form, n.to_bytes(width // 8, "little"))[0].hex()})'


for ty in WIDTHS:
    shape = 'f32x4' if ty == 'f32' else 'f64x2'
    for index, c in enumerate(constants(ty)):
        for left in (False, True):
            order = lambda x: (c, x) if left else (x, c)
            place = f'{index}_{"left" if left else "right"}'
            for op in COMPARE:
                # The first of the two if it is the one that the comparison looks for.
                choose = lambda x: order(x)[0] if compare(ty, op, *order(x)) else order(x)[1]
                a, b = (literal(ty, c), '(local.get $x)') if left else ('(local.get $x)', literal(ty, c))
                start = f'(param $x {ty}) (result {ty}) (local $y {ty})'
                name = f'{ty}_{op}_{place}'
                functions.append(f'  (func (export "{name}_select") {start}\n    (select {a} {b} ({ty}.{op} {a} {b})))')
                functions.append(f'  (func (export "{name}_if") {start}\n    (local.set $y {b})\n    (if ({ty}.{op} {a} {b}) (then (local.set $y {a})))\n    (local.get $y))')
                for x in special(ty):
                    for way in ('select', 'if'):
                        tests.append(f'(assert_return (invoke "{name}_{way}" {literal(ty, x)}) {literal(ty, choose(x))})')
                if c == 0 and not left:
                    # The constant is what a local has at the start.
                    functions.append(f'  (func (export "{name}_unset") {start}\n    (if ({ty}.{op} {a} {b}) (then (local.set $y {a})))\n    (local.get $y))')
                    tests += [f'(assert_return (invoke "{name}_unset" {literal(ty, x)}) {literal(ty, choose(x))})' for x in special(ty)]
                lanes = vector(ty, [c] * (128 // WIDTHS[ty][0]))
                a, b = (lanes, '(local.get $x)') if left else ('(local.get $x)', lanes)
                functions.append(f'  (func (export "{name}_lanes") (param $x v128) (result v128)\n    (v128.bitselect {a} {b} ({shape}.{op} {a} {b})))')
                for group in groups(ty):
                    tests.append(f'(assert_return (invoke "{name}_lanes" {vector(ty, group)}) {vector(ty, [choose(x) for x in group])})')
            for op, swapped in (('pmin', False), ('pmax', True)):
                name = f'{ty}_{op}_{place}'
                # `pmin(a, b)` is `b < a ? b : a` and `pmax(a, b)` is `a < b ? b : a`.
                better = lambda x, y: compare(ty, 'lt', x, y) if swapped else compare(ty, 'lt', y, x)
                choose = lambda x: order(x)[1] if better(*order(x)) else order(x)[0]
                splat = f'({shape}.splat {literal(ty, c)})'
                a, b = (splat, '(local.get $x)') if left else ('(local.get $x)', splat)
                functions.append(f'  (func (export "{name}") (param $x v128) (result v128)\n    ({shape}.{op} {a} {b}))')
                for group in groups(ty):
                    tests.append(f'(assert_return (invoke "{name}" {vector(ty, group)}) {vector(ty, [choose(x) for x in group])})')

# The constant comes from the caller, which LLVM may put together with the function.
for ty in WIDTHS:
    for op in COMPARE:
        x, y = '(local.get $a)', '(local.get $b)'
        functions.append(f'  (func $choose_{ty}_{op} (param $a {ty}) (param $b {ty}) (result {ty})\n    (select {x} {y} ({ty}.{op} {x} {y})))')
        for index, c in enumerate(constants(ty)):
            name = f'{ty}_{op}_{index}_call'
            functions.append(f'  (func (export "{name}") (param $x {ty}) (result {ty})\n    (call $choose_{ty}_{op} (local.get $x) {literal(ty, c)}))')
            tests += [f'(assert_return (invoke "{name}" {literal(ty, x)}) {literal(ty, x if compare(ty, op, x, c) else c)})' for x in special(ty)]

text = ';; Written by extremes.py.\n\n(module\n' + '\n'.join(functions) + '\n)\n\n' + '\n'.join(tests) + '\n'
pathlib.Path(__file__).with_suffix('.wast').write_text(text)
