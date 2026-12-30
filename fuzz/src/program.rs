//! Programs in which every value matters: each function mixes all its variables into its result, and the caller
//! uses that. A single wrong operation therefore shows, which it rarely does in the output of wasm-smith.

use crate::Random;

const I32: u8 = 0x7f;
const I64: u8 = 0x7e;
const F32: u8 = 0x7d;
const F64: u8 = 0x7c;
const TYPES: [u8; 4] = [I32, I64, F32, F64];

/// Global 0 counts down with each call and loop iteration; at zero, functions return at once and loops end.
const FUEL: i64 = 3000;
/// Globals after the fuel, one of each type.
const GLOBALS: u8 = 4;
/// Random bytes at the start of the memory, where most addresses point.
const DATA: usize = 4200;
/// Function indices.
const CANON32: u32 = 0;
const CANON64: u32 = 1;
const TOUCH: u32 = 2;
const FIRST: u32 = 3;

#[derive(Clone, PartialEq)]
struct Signature {
    params: Vec<u8>,
    result: u8,
}

pub fn generate(random: &mut Random) -> Vec<u8> {
    let count = 1 + random.below(6);
    let helpers = [(F32, F32), (F64, F64), (I32, I32)];
    let mut signatures: Vec<Signature> = helpers.into_iter().map(|(param, result)| Signature { params: vec![param], result }).collect();
    let mut bodies = vec![canonical(F32), canonical(F64), touch()];
    for _ in 0..count {
        let params = (0..random.below(5)).map(|_| pick(random, &TYPES)).collect();
        signatures.push(Signature { params, result: pick(random, &TYPES) });
    }
    for index in 0..count {
        let signature = signatures[FIRST as usize + index].clone();
        let mut locals = signature.params.clone();
        locals.extend((0..1 + random.below(7)).map(|_| pick(random, &TYPES)));
        let witness = locals.len();
        locals.push(I64);
        // Only earlier functions are called, so there is no recursion.
        let callable = signatures[..FIRST as usize + index].to_vec();
        let budget = 100 + random.below(900);
        let branchy = random.below(3) == 0;
        let mut body = Body { out: vec![], random, signatures: callable, locals, labels: vec![], witness, result: signature.result, budget, branchy };
        body.function(signature.params.len());
        bodies.push(body.out);
    }
    // The exported functions fill the tank first.
    for index in 0..count {
        let signature = signatures[FIRST as usize + index].clone();
        let mut out = vec![0, 0x41];
        signed(&mut out, FUEL);
        out.extend([0x24, 0]);
        (0..signature.params.len()).for_each(|p| out.extend([0x20, p as u8]));
        out.push(0x10);
        unsigned(&mut out, u64::from(FIRST) + index as u64);
        // The bits of a NaN are up to the engine.
        if let Some(canon) = canon(signature.result) {
            out.extend([0x10, canon as u8]);
        }
        out.push(0x0b);
        signatures.push(signature);
        bodies.push(out);
    }
    module(random, count, &signatures, &bodies)
}

fn module(random: &mut Random, count: usize, signatures: &[Signature], bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    let mut section = |id: u8, items: Vec<Vec<u8>>| {
        let mut content = vec![];
        unsigned(&mut content, items.len() as u64);
        items.iter().for_each(|i| content.extend(i));
        out.push(id);
        unsigned(&mut out, content.len() as u64);
        out.extend(content);
    };
    section(
        1,
        signatures
            .iter()
            .map(|s| {
                let mut ty = vec![0x60, s.params.len() as u8];
                ty.extend(&s.params);
                ty.extend([1, s.result]);
                ty
            })
            .collect(),
    );
    section(3, (0..signatures.len()).map(|i| vec![i as u8]).collect());
    section(4, vec![vec![0x70, 0, 16]]);
    section(5, vec![vec![1, 1, 3]]);
    section(
        6,
        vec![vec![I32, 1, 0x41, 0, 0x0b], vec![I32, 1, 0x41, 7, 0x0b], vec![I64, 1, 0x42, 9, 0x0b], vec![F32, 1, 0x43, 0, 0, 0x80, 0x3f, 0x0b], {
            let mut global = vec![F64, 1, 0x44];
            global.extend(1.5f64.to_le_bytes());
            global.push(0x0b);
            global
        }],
    );
    section(
        7,
        (0..count)
            .map(|i| vec![2, b'f', b'0' + i as u8, 0, FIRST as u8 + (count + i) as u8])
            .chain([vec![6, b'm', b'e', b'm', b'o', b'r', b'y', 2, 0]])
            .collect(),
    );
    // Entry i calls function i. The rest of the table stays empty.
    let mut elements = vec![0, 0x41, 0, 0x0b, FIRST as u8 + count as u8];
    elements.extend(0..FIRST as u8 + count as u8);
    section(9, vec![elements]);
    section(
        10,
        bodies
            .iter()
            .map(|b| {
                let mut body = vec![];
                unsigned(&mut body, b.len() as u64);
                body.extend(b);
                body
            })
            .collect(),
    );
    let mut data = vec![0, 0x41, 0, 0x0b];
    let bytes: Vec<u8> = (0..DATA).map(|_| random.next() as u8).collect();
    unsigned(&mut data, bytes.len() as u64);
    data.extend(bytes);
    section(11, vec![data]);
    out
}

/// Turns every NaN into the same one.
fn canonical(ty: u8) -> Vec<u8> {
    let mut out = vec![0, 0x20, 0];
    if ty == F32 {
        out.push(0x43);
        out.extend(f32::NAN.to_bits().to_le_bytes());
    } else {
        out.push(0x44);
        out.extend(f64::NAN.to_bits().to_le_bytes());
    }
    out.extend([0x20, 0, 0x20, 0, if ty == F32 { 0x5b } else { 0x61 }, 0x1b, 0x0b]);
    out
}

/// Changes every global but the fuel, and the eight bytes at the address that it is given.
fn touch() -> Vec<u8> {
    let mut out = vec![0];
    out.extend([0x23, 1, 0x41, 1, 0x6a, 0x24, 1]); // i32 + 1
    out.extend([0x23, 2, 0x42, 3, 0x7c, 0x24, 2]); // i64 + 3
    out.extend([0x23, 1, 0xb2, 0x24, 3, 0x23, 2, 0xb9, 0x24, 4]); // The others, made from those.
    let address = [0x20, 0, 0x41, 0xff, 0x1f, 0x71];
    out.extend(address);
    out.extend(address);
    out.extend([0x29, 0, 0, 0x42, 0x7f, 0x85, 0x37, 0, 0]); // All bits the other way round.
    out.extend([0x23, 1, 0x0b]);
    out
}

fn canon(ty: u8) -> Option<u32> {
    match ty {
        F32 => Some(CANON32),
        F64 => Some(CANON64),
        _ => None,
    }
}

fn pick<T: Copy>(random: &mut Random, from: &[T]) -> T {
    from[random.below(from.len())]
}

fn unsigned(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn signed(out: &mut Vec<u8>, mut value: i64) {
    while !(-64..64).contains(&value) {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8 & 0x7f);
}

struct Body<'a> {
    out: Vec<u8>,
    random: &'a mut Random,
    signatures: Vec<Signature>,
    /// Parameters, variables and, as they turn out to be needed, one counter per loop.
    locals: Vec<u8>,
    /// What a jump to each enclosing label carries. Loops are never carried anything.
    labels: Vec<Option<u8>>,
    /// A variable that only [`Body::probe`] changes.
    witness: usize,
    result: u8,
    /// Bytes after which only the simplest values and no statements follow, as building takes most of the time.
    budget: usize,
    /// Short values, so that more statements fit in, and most of them nest others.
    branchy: bool,
}

impl Body<'_> {
    fn function(&mut self, params: usize) {
        // Without fuel, return at once.
        self.out.extend([0x23, 0, 0x45, 0x04, 0x40]);
        self.constant(self.result);
        self.out.extend([0x0f, 0x0b]);
        self.burn();
        let count = 2 + self.random.below(9);
        self.statements(count, 4);
        self.mix();
        self.out.push(0x0b);
        let mut head = vec![];
        unsigned(&mut head, (self.locals.len() - params) as u64);
        self.locals[params..].iter().for_each(|&ty| head.extend([1, ty]));
        head.append(&mut self.out);
        self.out = head;
    }

    fn burn(&mut self) {
        self.out.extend([0x23, 0, 0x41, 1, 0x6b, 0x24, 0]);
    }

    /// Leaves the result: a number that depends on every variable.
    fn mix(&mut self) {
        self.out.extend([0x42, 0]);
        for (i, ty) in self.locals.clone().into_iter().enumerate() {
            self.local(0x20, i);
            self.bits(ty);
            // h = rotl(h ^ x, 23) * odd
            self.out.extend([0x85, 0x42, 23, 0x89, 0x42]);
            signed(&mut self.out, 0x9e37_79b9_7f4a_7c15u64 as i64);
            self.out.push(0x7e);
        }
        match self.result {
            I32 => self.out.extend([0x42, 32, 0x88, 0xa7]),
            I64 => {}
            F32 => self.out.extend([0x42, 32, 0x88, 0xa7, 0xbe]),
            _ => self.out.push(0xbf),
        }
    }

    fn bits(&mut self, ty: u8) {
        if let Some(canon) = canon(ty) {
            self.out.extend([0x10, canon as u8]);
        }
        match ty {
            I32 => self.out.push(0xad),
            F32 => self.out.extend([0xbc, 0xad]),
            F64 => self.out.push(0xbd),
            _ => {}
        }
    }

    fn local(&mut self, op: u8, index: usize) {
        self.out.push(op);
        unsigned(&mut self.out, index as u64);
    }

    fn any_local(&mut self, ty: u8) -> Option<usize> {
        let all: Vec<usize> = (0..self.locals.len()).filter(|&i| self.locals[i] == ty && i != self.witness).collect();
        if all.is_empty() { None } else { Some(pick(self.random, &all)) }
    }

    // ---- statements ----

    fn statements(&mut self, count: usize, depth: usize) {
        for _ in 0..count {
            if self.out.len() < self.budget {
                self.statement(depth);
            }
        }
    }

    /// `witness = rotl(witness, 7) ^ x`, where `x` is what a single instruction gives. Most other results are lost on their
    /// way through the next instructions, those of floating point above all, and mistakes with them.
    fn probe(&mut self) {
        let ty = pick(self.random, &TYPES);
        self.local(0x20, self.witness);
        self.out.extend([0x42, 7, 0x89]);
        match self.random.below(3) {
            0 => self.unary(ty, 0),
            1 => self.convert(ty, 0),
            _ => self.binary(ty, 0),
        }
        self.bits(ty);
        self.out.push(0x85);
        self.local(0x21, self.witness);
    }

    fn nested(&mut self, depth: usize) {
        let count = 1 + self.random.below(4);
        self.statements(count, depth - 1);
    }

    fn statement(&mut self, depth: usize) {
        if self.random.below(5) == 0 {
            return self.probe();
        }
        let nests = depth > 0 && self.branchy && self.random.below(2) == 0;
        match if nests { 9 + self.random.below(8) } else { self.random.below(if depth == 0 { 9 } else { 18 }) } {
            0..=3 => {
                // Loop counters may change too: fuel ends every loop.
                let ty = pick(self.random, &TYPES);
                let Some(local) = self.any_local(ty) else { return };
                self.value(ty, 4);
                self.local(0x21, local);
            }
            4 => {
                let global = 1 + self.random.below(GLOBALS as usize) as u8;
                self.value(TYPES[global as usize - 1], 3);
                self.out.extend([0x24, global]);
            }
            5 | 6 => {
                let (op, ty, align) = pick(
                    self.random,
                    &[
                        (0x36, I32, 2),
                        (0x37, I64, 3),
                        (0x38, F32, 2),
                        (0x39, F64, 3),
                        (0x3a, I32, 0),
                        (0x3b, I32, 1),
                        (0x3c, I64, 0),
                        (0x3d, I64, 1),
                        (0x3e, I64, 2),
                    ],
                );
                self.address();
                self.value(ty, 3);
                if let Some(canon) = canon(ty) {
                    self.out.extend([0x10, canon as u8]);
                }
                self.access(op, align);
            }
            7 => {
                // Up to 1023 bytes, which may overlap.
                self.address();
                if self.random.below(2) == 0 {
                    self.address()
                } else {
                    self.value(I32, 1)
                }
                let copy = self.random.below(2) == 0;
                if copy {
                    self.masked(0xfff);
                }
                if self.random.below(3) == 0 {
                    self.out.extend([0x41, 16]);
                } else {
                    self.value(I32, 1);
                    self.masked(1023);
                }
                self.out.extend(if copy { &[0xfc, 10, 0, 0][..] } else { &[0xfc, 11, 0] });
            }
            8 => {
                if self.random.below(4) == 0 {
                    self.out.extend([0x41, 1, 0x40, 0, 0x1a]);
                } else {
                    let ty = pick(self.random, &TYPES);
                    self.value(ty, 2);
                    self.out.push(0x1a);
                }
            }
            9..=11 => {
                self.value(I32, 3);
                self.out.extend([0x04, 0x40]);
                self.labels.push(None);
                self.nested(depth);
                if self.random.below(2) == 0 {
                    self.out.push(0x05);
                    self.nested(depth);
                }
                self.end();
            }
            12 | 13 => {
                self.out.extend([0x02, 0x40]);
                self.labels.push(None);
                self.nested(depth);
                self.jump();
                self.nested(depth);
                self.end();
            }
            14 | 15 => self.repeat(depth),
            16 => {
                // A switch: blocks in blocks, each with code after it.
                let cases = 1 + self.random.below(5);
                (0..cases).for_each(|_| {
                    self.out.extend([0x02, 0x40]);
                    self.labels.push(None);
                });
                let table = if self.random.below(3) == 0 {
                    self.byte();
                    50 + self.random.below(210)
                } else {
                    self.value(I32, 2);
                    self.masked(7);
                    self.random.below(9)
                };
                let targets: Vec<u8> = (0..table).map(|_| self.random.below(cases) as u8).collect();
                self.out.push(0x0e);
                unsigned(&mut self.out, targets.len() as u64);
                self.out.extend(targets);
                let default = self.random.below(cases) as u8;
                self.out.push(default);
                for _ in 0..cases {
                    self.end();
                    self.statements(1, depth - 1);
                    self.jump();
                }
            }
            _ => {
                // Leaves the function, sometimes.
                self.value(I32, 2);
                self.masked(15);
                self.out.extend([0x45, 0x04, 0x40]);
                self.labels.push(None);
                self.mix();
                self.out.push(0x0f);
                self.end();
            }
        }
    }

    fn end(&mut self) {
        self.out.push(0x0b);
        self.labels.pop();
    }

    /// `block { loop { if no fuel or counter == limit: leave; ...; continue } }`, and sometimes a loop that begins with it.
    fn repeat(&mut self, depth: usize) {
        let counter = self.locals.len();
        self.locals.push(I32);
        let limit = 1 + self.random.below(12) as u8;
        self.out.extend([0x41, 0]);
        self.local(0x21, counter);
        self.out.extend([0x02, 0x40, 0x03, 0x40]);
        self.labels.extend([None, None]);
        let leave = if self.random.below(3) == 0 {
            self.out.extend([0x03, 0x40]);
            self.labels.push(None);
            2
        } else {
            1
        };
        self.out.extend([0x23, 0, 0x45, 0x0d, leave]);
        self.burn();
        self.local(0x20, counter);
        self.out.extend([0x41, 1, 0x6a]);
        self.local(0x22, counter);
        self.out.extend([0x41, limit, 0x4b, 0x0d, leave]);
        self.nested(depth);
        self.jump();
        self.nested(depth);
        if leave == 2 {
            self.value(I32, 2);
            self.out.extend([0x0d, 0]);
            self.end();
            self.nested(depth);
        }
        if self.random.below(3) == 0 {
            self.value(I32, 2);
            self.out.extend([0x0d, 0]);
        } else {
            self.out.extend([0x0c, 0]);
        }
        self.end();
        self.end();
    }

    /// A conditional jump to any label that takes no value. Fuel and counters bound jumps back to a loop.
    fn jump(&mut self) {
        let labels: Vec<usize> = (0..self.labels.len()).filter(|&l| self.labels[l].is_none()).collect();
        if labels.is_empty() {
            return;
        }
        let label = pick(self.random, &labels);
        self.value(I32, 2);
        self.out.push(0x0d);
        unsigned(&mut self.out, (self.labels.len() - 1 - label) as u64);
    }

    // ---- values ----

    fn masked(&mut self, mask: i64) {
        self.out.push(0x41);
        signed(&mut self.out, mask);
        self.out.push(0x71);
    }

    /// A byte like those that interpreters branch on: often in a local first, and often a constant more or less.
    fn byte(&mut self) {
        self.value(I32, 2);
        self.masked(255);
        if self.random.below(2) == 0 {
            let local = self.locals.len();
            self.locals.push(I32);
            self.local(0x21, local);
            self.local(0x20, local);
        }
        if self.random.below(2) == 0 {
            self.out.push(0x41);
            signed(&mut self.out, self.random.below(80) as i64 - 20);
            self.out.push(0x6a + self.random.below(2) as u8);
        }
    }

    fn address(&mut self) {
        // Like a pointer with 32 bits, or one with 64 that is cut off.
        let (ty, constant, and, shl, add) = if self.random.below(3) == 0 { (I64, 0x42, 0x83, 0x86, 0x7c) } else { (I32, 0x41, 0x71, 0x74, 0x6a) };
        let mask = if self.random.below(4) == 0 { 0x7fff } else { 0xfff };
        // Indices and offsets of fields, before the pointer or after it. The sum stays within the first 64 KiB.
        let before = self.random.below(6) == 0;
        if before {
            self.index(ty, constant, and, shl);
        }
        self.value(ty, 2);
        self.out.push(constant);
        signed(&mut self.out, mask);
        self.out.push(and);
        if before {
            self.out.push(add);
        }
        if self.random.below(3) == 0 {
            self.index(ty, constant, and, shl);
            self.out.push(add);
        }
        if self.random.below(3) == 0 {
            let number = self.random.below(0x400) as i64;
            let (number, op) = match self.random.below(4) {
                0 => {
                    // Not below 0.
                    self.out.push(constant);
                    signed(&mut self.out, 0x400);
                    self.out.push(and + 1);
                    (number, add + 1)
                }
                // Compilers write 64 as minus -64.
                1 => (-number, add + 1),
                _ => (number, add),
            };
            self.out.push(constant);
            signed(&mut self.out, number);
            self.out.push(op);
        }
        if ty == I64 {
            self.out.push(0xa7);
        }
    }

    /// A number below 1024.
    fn index(&mut self, ty: u8, constant: u8, and: u8, shl: u8) {
        let shift = self.random.below(4) as i64;
        self.value(ty, 1);
        self.out.push(constant);
        signed(&mut self.out, 0x3ff >> shift);
        self.out.extend([and, constant]);
        signed(&mut self.out, shift);
        self.out.push(shl);
    }

    /// Some addresses and offsets meet, so that loads see what was stored.
    fn access(&mut self, op: u8, align: usize) {
        let align = self.random.below(align + 1) as u8;
        let offset = if self.random.below(3) == 0 { self.random.below(0x7000) } else { self.random.below(16) };
        self.out.extend([op, align]);
        unsigned(&mut self.out, offset as u64);
    }

    fn constant(&mut self, ty: u8) {
        const INTEGERS: [i64; 14] =
            [0, 1, -1, 2, 7, 16, 255, 65535, i32::MIN as i64, i32::MAX as i64, i64::MIN, i64::MAX, u32::MAX as i64, 0x0123_4567_89ab_cdef];
        const FLOATS: [f64; 16] = [
            0.0,
            -0.0,
            1.0,
            -1.0,
            0.5,
            2.5,
            -3.5,
            1e10,
            -2147483648.0,
            4294967295.0,
            9223372036854775808.0,
            1e-40,
            1.7e308,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        let bits = if self.random.below(3) == 0 { self.random.next() as i64 >> self.random.below(64) } else { pick(self.random, &INTEGERS) };
        let float = pick(self.random, &FLOATS);
        match ty {
            I32 => {
                self.out.push(0x41);
                signed(&mut self.out, i64::from(bits as i32));
            }
            I64 => {
                self.out.push(0x42);
                signed(&mut self.out, bits);
            }
            F32 => {
                self.out.push(0x43);
                self.out.extend((float as f32).to_le_bytes());
            }
            _ => {
                self.out.push(0x44);
                self.out.extend(float.to_le_bytes());
            }
        }
    }

    fn value(&mut self, ty: u8, depth: usize) {
        let depth = if self.branchy { depth.min(1) } else { depth };
        if depth == 0 || self.out.len() >= self.budget || self.random.below(8) == 0 {
            match self.any_local(ty) {
                Some(local) if self.random.below(3) > 0 => self.local(0x20, local),
                _ if self.random.below(4) == 0 => self.out.extend([0x23, 1 + TYPES.iter().position(|t| *t == ty).unwrap() as u8]),
                _ => self.constant(ty),
            }
            return;
        }
        let depth = depth - 1;
        if self.random.below(12) == 0 {
            return self.disturbed(ty, depth);
        }
        match self.random.below(20) {
            0..=7 => self.binary(ty, depth),
            8 | 9 => self.unary(ty, depth),
            10 | 11 => self.convert(ty, depth),
            12 | 13 => {
                self.address();
                match ty {
                    I32 => {
                        let (op, align) = pick(self.random, &[(0x28, 2), (0x2c, 0), (0x2d, 0), (0x2e, 1), (0x2f, 1)]);
                        self.access(op, align);
                    }
                    I64 => {
                        let (op, align) = pick(self.random, &[(0x29, 3), (0x30, 0), (0x31, 0), (0x32, 1), (0x33, 1), (0x34, 2), (0x35, 2)]);
                        self.access(op, align);
                    }
                    F32 => self.access(0x2a, 2),
                    _ => self.access(0x2b, 3),
                }
            }
            14 => {
                self.value(ty, depth);
                self.value(ty, depth);
                self.value(I32, depth);
                self.out.push(0x1b);
            }
            15 => {
                let Some(local) = self.any_local(ty) else { return self.constant(ty) };
                self.value(ty, depth);
                self.local(0x22, local);
            }
            16 => {
                self.value(I32, depth);
                self.out.extend([0x04, ty]);
                self.labels.push(Some(ty));
                self.value(ty, depth);
                self.out.push(0x05);
                self.statements(1, 0);
                self.value(ty, depth);
                self.end();
            }
            17 => {
                // A block left early with a value.
                self.out.extend([0x02, ty]);
                self.labels.push(Some(ty));
                self.value(ty, depth);
                self.value(I32, depth);
                self.out.extend([0x0d, 0, 0x1a]);
                self.statements(1, 0);
                self.value(ty, depth);
                self.end();
            }
            _ => self.call(ty, depth),
        }
    }

    /// `old op new`, where the place that `old` was read from is written before `op`: the old value must survive.
    fn disturbed(&mut self, ty: u8, depth: usize) {
        let (load, store, add) = match ty {
            I32 => (0x28, 0x36, 0x6a),
            I64 => (0x29, 0x37, 0x7c),
            F32 => (0x2a, 0x38, 0x92),
            _ => (0x2b, 0x39, 0xa0),
        };
        let at = self.random.below(4000) as i64;
        let constant = |body: &mut Self, value: i64| {
            body.out.push(0x41);
            signed(&mut body.out, value);
        };
        let global = 1 + TYPES.iter().position(|t| *t == ty).unwrap() as u8;
        match self.random.below(6) {
            kind @ (0 | 1) => {
                // By a function.
                let read = |body: &mut Self| {
                    if kind == 0 {
                        return body.out.extend([0x23, global]);
                    }
                    constant(body, at);
                    body.out.extend([load, 0, 0]);
                };
                read(self);
                constant(self, at);
                self.out.extend([0x10, TOUCH as u8, 0x1a]);
                read(self);
            }
            2 => {
                self.out.extend([0x23, global]);
                self.value(ty, depth);
                self.out.extend([0x24, global, 0x23, global]);
            }
            3 => {
                constant(self, at);
                self.out.extend([load, 0, 0]);
                constant(self, at);
                self.value(ty, depth);
                if let Some(canon) = canon(ty) {
                    self.out.extend([0x10, canon as u8]);
                }
                self.out.extend([store, 0, 0]);
                constant(self, at);
                self.out.extend([load, 0, 0]);
            }
            _ => {
                // Copies of 16 bytes have code of their own. Here they overlap what is read and, often, themselves.
                constant(self, at);
                self.out.extend([load, 0, 0]);
                let (to, from) = (at - self.random.below(12) as i64, at + self.random.below(24) as i64 - 12);
                constant(self, to.max(0));
                constant(self, from.max(0));
                let size = pick(self.random, &[16, 16, 16, 13, 40]);
                constant(self, size);
                self.out.extend([0xfc, 10, 0, 0]);
                constant(self, at);
                self.out.extend([load, 0, 0]);
            }
        }
        self.out.push(add);
    }

    fn call(&mut self, ty: u8, depth: usize) {
        let all: Vec<usize> = (0..self.signatures.len()).filter(|&i| self.signatures[i].result == ty).collect();
        if all.is_empty() {
            return self.binary(ty, depth);
        }
        let function = pick(self.random, &all);
        for param in self.signatures[function].params.clone() {
            self.value(param, depth);
        }
        if self.random.below(3) > 0 {
            self.out.extend([0x10, function as u8]);
            return;
        }
        // Through the table: this entry or, rarely, any, which traps if the type is another one.
        if self.random.below(40) == 0 {
            self.value(I32, 0)
        } else {
            self.out.extend([0x41, function as u8])
        }
        self.out.extend([0x11, function as u8, 0]);
    }

    fn binary(&mut self, ty: u8, depth: usize) {
        let op = match ty {
            I32 if self.random.below(4) == 0 => return self.compare(depth),
            I32 => 0x6a + self.random.below(15) as u8,
            I64 => 0x7c + self.random.below(15) as u8,
            F32 => 0x92 + self.random.below(7) as u8,
            _ => 0xa0 + self.random.below(7) as u8,
        };
        // The smallest number divided by -1: a trap, but a remainder of zero.
        if matches!(op, 0x6f | 0x81) && self.random.below(4) == 0 {
            let (minimum, constant) = if ty == I32 { (i64::from(i32::MIN), 0x41) } else { (i64::MIN, 0x42) };
            self.out.push(constant);
            signed(&mut self.out, minimum);
            self.out.push(constant);
            signed(&mut self.out, -1);
            // Hidden from the compiler, or it would do the division itself.
            self.value(ty, 0);
            self.out.extend(if ty == I32 { [0x41, 0, 0x6c, 0x6a] } else { [0x42, 0, 0x7e, 0x7c] });
            self.out.push(op);
            return;
        }
        self.value(ty, depth);
        // What the first operand read must not change with what happens now.
        if self.random.below(5) == 0 {
            self.statements(1, 0);
        }
        self.value(ty, depth);
        // Zero is rarely divided by.
        if matches!(op, 0x6d..=0x70 | 0x7f..=0x82) && self.random.below(50) > 0 {
            self.out.extend(if ty == I32 { [0x41, 1, 0x72] } else { [0x42, 1, 0x84] });
        }
        // The sign of a NaN is up to the engine.
        if matches!(op, 0x98 | 0xa6) {
            self.out.extend([0x10, canon(ty).unwrap() as u8]);
        }
        self.out.push(op);
    }

    fn compare(&mut self, depth: usize) {
        let ty = pick(self.random, &TYPES);
        let (first, count) = match ty {
            I32 => (0x46, 10),
            I64 => (0x51, 10),
            F32 => (0x5b, 6),
            _ => (0x61, 6),
        };
        self.value(ty, depth);
        self.value(ty, depth);
        let op = first + self.random.below(count) as u8;
        self.out.push(op);
    }

    fn unary(&mut self, ty: u8, depth: usize) {
        if matches!(ty, F32 | F64) && self.random.below(6) == 0 {
            // A sign in front of a number, which must not become part of it.
            let (from, convert) =
                pick(self.random, if ty == F32 { &[(0x41, 0xb2), (0x41, 0xb3), (0x42, 0xb5)] } else { &[(0x41, 0xb7), (0x41, 0xb8), (0x42, 0xba)] });
            self.out.push(from);
            signed(&mut self.out, self.random.below(1000) as i64);
            self.out.extend([convert, if ty == F32 { 0x8c } else { 0x9a }]);
            return;
        }
        let op = match ty {
            I32 => pick(self.random, &[0x67, 0x68, 0x69, 0xc0, 0xc1, 0x45, 0x50]),
            I64 => pick(self.random, &[0x79, 0x7a, 0x7b, 0xc2, 0xc3, 0xc4]),
            F32 => 0x8b + self.random.below(7) as u8,
            _ => 0x99 + self.random.below(7) as u8,
        };
        if matches!(op, 0x8d..=0x90 | 0x9b..=0x9e) && self.random.below(3) > 0 {
            self.halves(ty, depth);
        } else {
            self.value(if op == 0x50 { I64 } else { ty }, depth);
        }
        self.out.push(op);
    }

    /// A multiple of 0.5 from -8 to 7.5, for what rounds: most other numbers here are whole ones, or too large for a fraction.
    fn halves(&mut self, ty: u8, depth: usize) {
        self.value(I32, depth);
        self.out.extend([0x41, 0x1f, 0x71, 0x41, 0x10, 0x6b]); // & 31, - 16
        if ty == F32 {
            self.out.extend([0xb2, 0x43]);
            self.out.extend(0.5f32.to_le_bytes());
            self.out.push(0x94);
        } else {
            self.out.extend([0xb7, 0x44]);
            self.out.extend(0.5f64.to_le_bytes());
            self.out.push(0xa2);
        }
    }

    fn convert(&mut self, ty: u8, depth: usize) {
        // Operand and opcode. Conversions that trap are rare.
        let traps = self.random.below(60) == 0;
        let (from, op): (u8, &[u8]) = match ty {
            I32 if traps => pick(self.random, &[(F32, &[0xa8][..]), (F32, &[0xa9]), (F64, &[0xaa]), (F64, &[0xab])]),
            I32 => pick(self.random, &[(I64, &[0xa7][..]), (F32, &[0xbc]), (F32, &[0xfc, 0]), (F32, &[0xfc, 1]), (F64, &[0xfc, 2]), (F64, &[0xfc, 3])]),
            I64 if traps => pick(self.random, &[(F32, &[0xae][..]), (F32, &[0xaf]), (F64, &[0xb0]), (F64, &[0xb1])]),
            I64 => pick(
                self.random,
                &[(I32, &[0xac][..]), (I32, &[0xad]), (F64, &[0xbd]), (F32, &[0xfc, 4]), (F32, &[0xfc, 5]), (F64, &[0xfc, 6]), (F64, &[0xfc, 7])],
            ),
            F32 => pick(self.random, &[(I32, &[0xb2][..]), (I32, &[0xb3]), (I64, &[0xb4]), (I64, &[0xb5]), (F64, &[0xb6]), (I32, &[0xbe])]),
            _ => pick(self.random, &[(I32, &[0xb7][..]), (I32, &[0xb8]), (I64, &[0xb9]), (I64, &[0xba]), (F32, &[0xbb]), (I64, &[0xbf])]),
        };
        self.value(from, depth);
        if matches!(op, [0xbc | 0xbd]) {
            self.out.extend([0x10, canon(from).unwrap() as u8]);
        }
        self.out.extend(op);
    }
}
