#!/usr/bin/env python3
"""Writes atomics.wast: every atomic instruction of every width, in memories of all kinds, with numbers that have bits to lose.

The answers are computed here, apart from the converter."""
import pathlib

WIDTHS = [('i32', 4, '', ''), ('i64', 8, '', ''), ('i32', 1, '8', '_u'), ('i32', 2, '16', '_u'),
          ('i64', 1, '8', '_u'), ('i64', 2, '16', '_u'), ('i64', 4, '32', '_u')]
STEPS = {'add': lambda a, b: a + b, 'sub': lambda a, b: a - b, 'and': lambda a, b: a & b, 'or': lambda a, b: a | b,
         'xor': lambda a, b: a ^ b, 'xchg': lambda a, b: b}
FIRST = 0xf0e1d2c3b4a59687
OPERAND = {'i32': 0x9c3b7ae5, 'i64': 0x8d2c6bf49c3b7ae5}
UNALIGNED = '"unaligned atomic"'


class Module:
    """One with its memory number `memory` in use, whose addresses have the type `at`."""

    def __init__(self, memories, memory, at):
        self.memories, self.at, self.which = memories, at, f' {memory}' if memory else ''
        self.functions, self.tests, self.names = [], [], 0
        self.set = self.function(f'(param $x i64) (i64.store{self.which} ({at}.const 0) (local.get $x)) '
                                 f'(i64.store{self.which} ({at}.const 8) (i64.const -1))')
        self.get = self.function(f'(param $a {at}) (result i64) (i64.load{self.which} (local.get $a))')

    def function(self, text):
        self.names += 1
        self.functions.append(f'  (func (export "f{self.names}") {text})')
        return f'f{self.names}'

    def expect(self, name, arguments, result=None):
        call = f'(invoke "{name}" {" ".join(f"({t}.const {v:#x})" for t, v in arguments)})'
        self.tests.append(call if result is None else f'(assert_return {call} ({result[0]}.const {result[1]:#x}))')

    def trap(self, name, arguments, why):
        self.tests.append(f'(assert_trap (invoke "{name}" {" ".join(f"({t}.const {v:#x})" for t, v in arguments)}) {why})')

    def text(self):
        return '\n'.join(['(module', *(f'  (memory {m})' for m in self.memories), *self.functions, ')', *self.tests]) + '\n'


def accesses(module):
    at, which = module.at, module.which
    for ty, size, narrow, sign in WIDTHS:
        mask, place, operand = (1 << 8 * size) - 1, 8 - size, OPERAND[ty]
        shift = 8 * place
        old = FIRST >> shift & mask

        def changed(new):
            return FIRST & ~(mask << shift) & (1 << 64) - 1 | (new & mask) << shift

        # At the end of the first eight bytes, with an offset that reaches it from an address that is not a multiple of anything.
        near = (at, 1)
        offset = f'{which} offset={place - 1}'
        for how, address in ((offset, near), (f'{which} offset=0', (at, place))) if place else ((which, (at, 0)),):
            load = module.function(f'(param {at}) (result {ty}) ({ty}.atomic.load{narrow}{sign}{how} (local.get 0))')
            store = module.function(f'(param {at} {ty}) ({ty}.atomic.store{narrow}{how} (local.get 0) (local.get 1))')
            module.expect(module.set, [('i64', FIRST)])
            module.expect(load, [address], (ty, old))
            module.expect(store, [address, (ty, operand)])
            module.expect(module.get, [(at, 0)], ('i64', changed(operand)))
            for name, step in STEPS.items():
                f = module.function(f'(param {at} {ty}) (result {ty}) ({ty}.atomic.rmw{narrow}.{name}{sign}{how} (local.get 0) (local.get 1))')
                module.expect(module.set, [('i64', FIRST)])
                module.expect(f, [address, (ty, operand)], (ty, old))
                module.expect(module.get, [(at, 0)], ('i64', changed(step(old, operand))))
            f = module.function(f'(param {at} {ty} {ty}) (result {ty}) ({ty}.atomic.rmw{narrow}.cmpxchg{sign}{how} (local.get 0) (local.get 1) (local.get 2))')
            module.expect(module.set, [('i64', FIRST)])
            module.expect(f, [address, (ty, old ^ 1), (ty, operand)], (ty, old))
            module.expect(module.get, [(at, 0)], ('i64', FIRST))
            # Bits beyond the width do not count.
            beyond = old if narrow == '' else old | 1 << 8 * size
            module.expect(f, [address, (ty, beyond), (ty, operand)], (ty, old))
            module.expect(module.get, [(at, 0)], ('i64', changed(operand)))
            if size > 1:
                wrong = (at, address[1] + 1)
                module.trap(load, [wrong], UNALIGNED)
                module.trap(store, [wrong, (ty, 0)], UNALIGNED)
                module.trap(f, [wrong, (ty, 0), (ty, 0)], UNALIGNED)
            beyond = (at, 65536 + address[1] - place)
            for name, more in ((load, 0), (store, 1), (f, 2)):
                module.trap(name, [beyond] + [(ty, 0)] * more, '"out of bounds memory access"')
        module.expect(module.get, [(at, 8)], ('i64', (1 << 64) - 1))


def waiting(module, shared):
    at, which = module.at, module.which
    module.expect(module.set, [('i64', FIRST)])
    notify = module.function(f'(param {at} i32) (result i32) (memory.atomic.notify{which} offset=4 (local.get 0) (local.get 1))')
    module.expect(notify, [(at, 0), ('i32', 1)], ('i32', 0))
    module.trap(notify, [(at, 2), ('i32', 1)], UNALIGNED)
    module.trap(notify, [(at, 65532), ('i32', 1)], '"out of bounds memory access"')
    for ty, size, value in (('i32', 4, FIRST & 0xffffffff), ('i64', 8, FIRST)):
        wait = module.function(f'(param {at} {ty} i64) (result i32) (memory.atomic.wait{8 * size}{which} (local.get 0) (local.get 1) (local.get 2))')
        if not shared:
            module.trap(wait, [(at, 0), (ty, value), ('i64', 0)], '"expected shared memory"')
            continue
        module.expect(wait, [(at, 0), (ty, value ^ 1), ('i64', 0)], ('i32', 1))
        module.expect(wait, [(at, 0), (ty, value ^ 1), ('i64', (1 << 64) - 1)], ('i32', 1))
        module.expect(wait, [(at, 0), (ty, value), ('i64', 0)], ('i32', 2))
        module.expect(wait, [(at, 0), (ty, value), ('i64', 1000)], ('i32', 2))
        module.trap(wait, [(at, size // 2), (ty, value), ('i64', 0)], UNALIGNED)
        module.trap(wait, [(at, 65536), (ty, value), ('i64', 0)], '"out of bounds memory access"')


def order(module):
    """Whatever was read before stays as it was, and an unused result changes nothing."""
    at, which = module.at, module.which
    a = f'({at}.const 0)'
    f = module.function(f'(result i64) (i64.sub (i64.load{which} {a}) (i64.atomic.rmw.add{which} {a} (i64.atomic.rmw.xchg{which} {a} (i64.const 5))))')
    module.expect(module.set, [('i64', 1000)])
    module.expect(f, [], ('i64', 995))
    module.expect(module.get, [(at, 0)], ('i64', 1005))
    f = module.function(f'(drop (i64.atomic.rmw.add{which} {a} (i64.const 7))) (atomic.fence) (drop (i64.atomic.load{which} {a}))')
    module.expect(f, [])
    module.expect(module.get, [(at, 0)], ('i64', 1012))
    f = module.function(f'(result i32) (local $n i32) (loop $again (local.set $n (i32.add (local.get $n) (i32.const 1))) '
                        f'(br_if $again (i64.ne (i64.atomic.rmw.sub{which} {a} (i64.const 1)) (i64.const 1)))) (local.get $n)')
    module.expect(f, [], ('i32', 1012))


parts = []
for memories, memory, at, shared in ((['1 1 shared'], 0, 'i32', True), (['1'], 0, 'i32', False), (['i64 1 1 shared'], 0, 'i64', True),
                                     (['1', '1 2 shared'], 1, 'i32', True), (['i64 1', '1'], 1, 'i32', False)):
    module = Module(memories, memory, at)
    accesses(module)
    waiting(module, shared)
    order(module)
    parts.append(module.text())
for text in ('(module (memory 1 1) (func (drop (i32.atomic.load16_u align=1 (i32.const 0)))))',
             '(module (memory 1 1) (func (drop (i64.atomic.rmw32.or_u align=8 (i32.const 0) (i64.const 0)))))',
             '(module (memory 1 1) (func (drop (memory.atomic.notify align=2 (i32.const 0) (i32.const 0)))))'):
    parts.append(f'(assert_invalid {text} "atomic alignment must be natural")\n')
parts.append('(assert_invalid (module (memory 1 1) (func (result i32) (i32.atomic.rmw.add (i32.const 0) (i64.const 0)))) "type mismatch")\n')
parts.append('(assert_invalid (module (memory 1 shared)) "shared memory must have maximum")\n')
head = ';; Made by atomics.py. Do not edit.\n\n'
pathlib.Path(__file__).with_name('atomics.wast').write_text(head + '\n'.join(parts))
