//! A cursor over a function body. Bodies are decoded by hand because the IR is keyed by opcode byte.

use crate::ir::Ty;

/// Why a function cannot be translated.
pub type Unsupported = &'static str;

pub struct Reader<'a> {
    bytes: &'a [u8],
    pub pos: usize,
}

/// `wasmparser` checks section framing but not bodies, so running off the end is reported, not trusted.
const TRUNCATED: Unsupported = "malformed function body";

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, pos: 0 }
    }

    #[inline]
    pub fn byte(&mut self) -> Result<u8, Unsupported> {
        let byte = *self.bytes.get(self.pos).ok_or(TRUNCATED)?;
        self.pos += 1;
        Ok(byte)
    }

    pub fn take<const N: usize>(&mut self) -> Result<[u8; N], Unsupported> {
        let bytes = self.bytes.get(self.pos..self.pos + N).ok_or(TRUNCATED)?;
        self.pos += N;
        Ok(bytes.try_into().unwrap())
    }

    #[inline]
    pub fn u32(&mut self) -> Result<u32, Unsupported> {
        let (mut value, mut shift) = (0u64, 0);
        loop {
            let byte = self.byte()?;
            value |= ((byte & 127) as u64) << shift;
            shift += 7;
            if byte < 128 {
                return u32::try_from(value).map_err(|_| TRUNCATED);
            }
            if shift > 28 {
                return Err(TRUNCATED);
            }
        }
    }

    pub fn signed(&mut self) -> Result<i64, Unsupported> {
        let (mut value, mut shift) = (0i64, 0);
        loop {
            let byte = self.byte()?;
            value |= ((byte & 127) as i64) << shift;
            shift += 7;
            if byte < 128 {
                return Ok(if shift < 64 && byte & 64 != 0 { value | -1i64 << shift } else { value });
            }
            if shift > 63 {
                return Err(TRUNCATED);
            }
        }
    }

    pub fn value_type(&mut self) -> Result<Ty, Unsupported> {
        value_type(self.byte()?)
    }

    /// Reads the immediates of any opcode this version supports and discards them.
    pub fn skip_immediates(&mut self, op: u8) -> Result<(), Unsupported> {
        match op {
            0x02..=0x04 | 0x41 | 0x42 => {
                self.signed()?;
            }
            0x0c | 0x0d | 0x10 | 0x20..=0x24 => {
                self.u32()?;
            }
            0x0e => {
                for _ in 0..=self.u32()? {
                    self.u32()?;
                }
            }
            0x11 => {
                self.u32()?;
                self.u32()?;
            }
            0x1c => {
                for _ in 0..self.u32()? {
                    self.value_type()?;
                }
            }
            0x28..=0x3e => {
                self.memarg()?;
            }
            0x3f | 0x40 => {
                self.byte()?;
            }
            0x43 => {
                self.take::<4>()?;
            }
            0x44 => {
                self.take::<8>()?;
            }
            0xfc => match self.u32()? {
                0..=7 => {}
                10 => {
                    self.take::<2>()?;
                }
                11 => {
                    self.byte()?;
                }
                _ => return Err("bulk table or passive segment operation"),
            },
            0x00 | 0x01 | 0x05 | 0x0b | 0x0f | 0x1a | 0x1b | 0x45..=0xc4 => {}
            other => return Err(unsupported(other)),
        }
        Ok(())
    }

    /// Alignment is only a hint, so just the offset is returned.
    pub fn memarg(&mut self) -> Result<u32, Unsupported> {
        if self.u32()? & 64 != 0 {
            return Err("several memories");
        }
        self.u32()
    }

    /// After an unconditional jump: moves to the `else` or `end` that closes the current block.
    pub fn skip_dead_code(&mut self) -> Result<(), Unsupported> {
        let mut depth = 0;
        loop {
            let at = self.pos;
            let op = self.byte()?;
            match op {
                0x02..=0x04 => depth += 1,
                0x05 | 0x0b if depth == 0 => {
                    self.pos = at;
                    return Ok(());
                }
                0x0b => depth -= 1,
                _ => {}
            }
            self.skip_immediates(op)?;
        }
    }
}

pub fn value_type(byte: u8) -> Result<Ty, Unsupported> {
    Ok(match byte {
        0x7f => Ty::I32,
        0x7e => Ty::I64,
        0x7d => Ty::F32,
        0x7c => Ty::F64,
        _ => return Err("v128 or reference type"),
    })
}

pub fn unsupported(op: u8) -> Unsupported {
    match op {
        0x06..=0x0a | 0x18 | 0x19 | 0x1f => "exception handling",
        0x12..=0x15 => "tail call or typed function reference",
        0x25 | 0x26 | 0xd0..=0xd6 => "reference type operation",
        0xfb => "garbage collection",
        0xfd => "SIMD",
        0xfe => "threads",
        _ => "unknown opcode",
    }
}
