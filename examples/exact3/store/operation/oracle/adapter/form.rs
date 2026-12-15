use crate::ffi;
use alloc::vec::Vec;
use core::{fmt, mem::size_of};

include!(concat!(env!("S"), "/types.rs"));
fn ty(t: u64) -> Type {
    [Type::Text, Type::Int, Type::Bool][t as usize - 1]
}
fn result(e: u64) -> Result<(), Refusal> {
    use self::Limit as L;
    use Kind::*;
    let found = (e >> 32) as usize;
    let bound = ((e >> 20) & 4095) as usize;
    let kind = match e & 255 {
        0 => return Ok(()),
        1 => Magic,
        2 => Digest,
        3 => Header,
        4 => Encoding,
        5 => TrailingBytes,
        6 => Limit {
            what: [
                L::Params,
                L::Instructions,
                L::Stack,
                L::Slots,
                L::Reads,
                L::Sets,
                L::Fields,
                L::LiteralBytes,
                L::KeyArity,
            ][((e >> 16) & 15) as usize - 1],
            found,
            bound,
        },
        7 => Param,
        8 => Code,
        9 => UnboundSlot,
        10 => Collection,
        11 => Arity,
        12 => EmptySet,
        13 => FieldOrder,
        14 => SlotOrder,
        15 => ReadAfterSet,
        16 => StackUnderflow,
        17 => StackNotEmpty,
        18 => Operand {
            expected: ty(bound as u64),
            found: ty(found as u64),
        },
        _ => panic!("ABI status {e}"),
    };
    Err(Refusal {
        kind,
        at: (((e >> 8) & 255) as u16).checked_sub(1),
    })
}
pub struct Builder {
    buf: Vec<u8>,
    pos: u32,
    header: Result<(), Refusal>,
}
impl Builder {
    pub fn new(params: &[Type], codes: u8) -> Self {
        let mut buf = alloc::vec![0;24+259*MAX_INSTRUCTIONS];
        let tags: Vec<u8> = params.iter().map(|&t| t as u8).collect();
        let header = result(ffi::op_begin(&tags, codes, &mut buf).unwrap());
        Self {
            buf,
            pos: 16 + tags.len() as u32,
            header,
        }
    }
    pub fn push(&mut self, instruction: Instruction<'_>) -> Result<(), Refusal> {
        self.header?;
        use Instruction::*;
        let mut text = &[][..];
        let mut numbers = [0; MAX_FIELDS];
        let mut fields = &[][..];
        let mut bits = 0;
        let (tag, a, b, c, d) = match instruction {
            Param(n) => (0, n as u32, 0, 0, 0),
            Field { slot, field, ty } => (1, slot as u32, field, ty as u32, 0),
            Text(s) => {
                text = s.as_bytes();
                (2, 0, 0, 0, 0)
            }
            Int(n) => {
                bits = n as u64;
                (3, 0, 0, 0, 0)
            }
            Bool(v) => (4, v as u32, 0, 0, 0),
            Bytes => (5, 0, 0, 0, 0),
            Compare(c) => (6, c as u32, 0, 0, 0),
            And => (7, 0, 0, 0, 0),
            Or => (8, 0, 0, 0, 0),
            Not => (9, 0, 0, 0, 0),
            Key {
                collection,
                arity,
                slot,
                absent,
            } => (
                10,
                collection as u32,
                arity as u32,
                slot as u32,
                absent as u32,
            ),
            Require { code } => (11, code as u32, 0, 0, 0),
            Set {
                collection,
                slot,
                fields: f,
            } => {
                fields = match f.0 {
                    FieldWords::Native(ns) => ns,
                    FieldWords::Encoded(_) => {
                        for (i, n) in f.iter().enumerate() {
                            numbers[i] = n;
                        }
                        &numbers[..f.len()]
                    }
                };
                (12, collection as u32, slot as u32, 0, 0)
            }
        };
        let mut next = [0];
        result(
            ffi::op_append(
                &mut self.buf,
                self.pos,
                tag,
                a,
                b,
                c,
                d,
                bits,
                text,
                fields,
                &mut next,
            )
            .unwrap(),
        )?;
        self.pos = next[0];
        Ok(())
    }
    pub fn finish(mut self) -> Result<Vec<u8>, Refusal> {
        self.header?;
        self.buf.truncate(self.pos as usize);
        result(ffi::op_finish(&self.buf).unwrap())?;
        Ok(self.buf)
    }
}
#[derive(Debug, Clone, Copy)]
struct Params {
    types: [Type; MAX_PARAMS],
    count: usize,
}
#[derive(Debug)]
pub struct Form<'a> {
    bytes: &'a [u8],
    params: Params,
    codes: u8,
    code: [Instruction<'a>; MAX_INSTRUCTIONS],
    pub(crate) count: usize,
    pub(crate) cache: [u32; 97],
}
#[derive(Debug)]
pub struct Checked {
    bytes: Vec<u8>,
    view: [u64; 586],
    cache: [u32; 97],
}
impl Checked {
    pub fn new(bytes: Vec<u8>) -> Result<Self, Refusal> {
        let mut ret = Self {
            bytes: alloc::vec![0; bytes.len()],
            view: [0; 586],
            cache: [0; 97],
        };
        result(ffi::op_checked(&bytes, &mut ret.bytes, &mut ret.cache).unwrap())?;
        result(ffi::op_describe(&ret.bytes, &mut ret.cache, &mut ret.view).unwrap())?;
        Ok(ret)
    }
    pub fn form(&self) -> Form<'_> {
        Form::view(&self.bytes, &self.view, self.cache)
    }
}
impl<'a> Form<'a> {
    pub fn decode(bytes: &'a [u8]) -> Result<Self, Refusal> {
        let mut view = [0; 586];
        let mut cache = [0; 97];
        result(ffi::op_describe(bytes, &mut cache, &mut view).unwrap())?;
        Ok(Self::view(bytes, &view, cache))
    }
    fn view(bytes: &'a [u8], v: &[u64], cache: [u32; 97]) -> Self {
        use Instruction::*;
        let mut params = Params {
            types: [Type::Bool; MAX_PARAMS],
            count: v[0] as usize,
        };
        for i in 0..params.count {
            params.types[i] = ty(v[2 + i]);
        }
        let mut code = [Bytes; MAX_INSTRUCTIONS];
        for (item, w) in code
            .iter_mut()
            .take(cache[0] as usize)
            .zip(v[10..].chunks_exact(6))
        {
            let a = w[1] as usize;
            let b = w[2] as usize;
            let c = w[3] as usize;
            let d = w[4] as usize;
            *item = match w[0] {
                0 => Param(a as u8),
                1 => Field {
                    slot: a as u8,
                    field: b as u32,
                    ty: ty(w[3]),
                },
                2 => Text(core::str::from_utf8(&bytes[a..a + b]).unwrap()),
                3 => Int(w[1] as i64),
                4 => Bool(a != 0),
                5 => Bytes,
                6 => {
                    use self::Compare::*;
                    Compare([Eq, Ne, Lt, Le, Gt, Ge][a])
                }
                7 => And,
                8 => Or,
                9 => Not,
                10 => Key {
                    collection: a as u16,
                    arity: b as u8,
                    slot: c as u8,
                    absent: d as u8,
                },
                11 => Require { code: a as u8 },
                12 => Set {
                    collection: a as u16,
                    slot: b as u8,
                    fields: Fields::encoded(&bytes[d..d + 4 * c]),
                },
                _ => unreachable!(),
            };
        }
        Self {
            bytes,
            params,
            codes: v[1] as u8,
            code,
            count: cache[0] as usize,
            cache,
        }
    }
}
