//! Carried columns: a property a node holds only while its plan sets it (LLP 1190 C4).
//! Adapter over the K port in examples/exact3/engine/core/fields/columns.lsrk. K builds
//! each set's bytes, decides each write, looks columns up and encodes the wire. The
//! adapter keeps the session's shared text handles that `Set::rows` lends.
use super::{Operand, Text};
use crate::CoreFault;
use alloc::{rc::Rc, string::String, vec::Vec};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kind {
    Str,
    Bool,
    Int,
    Float,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Value {
    Str(Text),
    Bool(bool),
    Int(i64),
    Float(u64),
}

pub trait Set {
    fn rows(&self) -> &[(u16, Value)];
    fn get(&self, column: u16) -> Option<&Value>;
    fn same(&self, other: &dyn Set) -> bool;
    fn bytes(&self) -> usize;
    fn encode(&self, bytes: &mut Vec<u8>);
    /// The K set this set is, where K built it.
    #[doc(hidden)]
    fn k_bytes(&self) -> Option<&[u8]> {
        None
    }
}

pub(crate) struct Rows {
    k: Vec<u8>,
    rows: Vec<(u16, Value)>,
}

fn k_found(word: u64) -> Option<usize> {
    (word >> 32 != 0).then_some(word as u32 as usize)
}

impl Set for Rows {
    fn rows(&self) -> &[(u16, Value)] {
        &self.rows
    }
    fn get(&self, column: u16) -> Option<&Value> {
        let at = k_found(core_k::core_columns_find(&self.k, column.into()).unwrap())?;
        Some(&self.rows[at].1)
    }
    fn same(&self, other: &dyn Set) -> bool {
        match other.k_bytes() {
            Some(k) => core_k::core_columns_same(&self.k, k).unwrap(),
            None => self.rows == other.rows(),
        }
    }
    fn bytes(&self) -> usize {
        core_k::core_columns_wire_size(&self.k).unwrap() as usize
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        let at = bytes.len();
        bytes.resize(at + self.bytes(), 0);
        let n = core_k::core_columns_encode(&self.k, &mut bytes[at..]).unwrap();
        assert_eq!(at + n as usize, bytes.len());
    }
    fn k_bytes(&self) -> Option<&[u8]> {
        Some(&self.k)
    }
}

/// The kind, word and text K takes for a value.
pub(crate) fn k_value<R>(value: &Value, f: impl FnOnce(u32, u64, &[u8]) -> R) -> R {
    match value {
        Value::Str(s) => s.with_str(|s| f(0, 0, s.as_bytes())),
        Value::Bool(b) => f(1, u64::from(*b), &[]),
        Value::Int(n) => f(2, *n as u64, &[]),
        Value::Float(bits) => f(3, *bits, &[]),
    }
}

/// Run one K builder into a buffer it sizes. `None` is unchanged, an empty
/// vector is no set or record.
pub(crate) fn k_build(
    hint: usize,
    mut build: impl FnMut(&mut [u8]) -> u64,
) -> Result<Option<Vec<u8>>, CoreFault> {
    let mut dst = Vec::new();
    dst.try_reserve_exact(hint)?;
    dst.resize(hint, 0);
    loop {
        let r = build(&mut dst);
        let len = (r >> 32) as usize;
        match r & 255 {
            0 => return Ok(None),
            1 => return Ok(Some(Vec::new())),
            2 => {
                dst.truncate(len);
                return Ok(Some(dst));
            }
            3 => {
                dst.try_reserve_exact(len - dst.len())?;
                dst.resize(len, 0);
            }
            code => panic!("K builder refused a valid input: {code}"),
        }
    }
}

/// A K set for a set K did not build: each row written through K.
fn k_of(set: &dyn Set) -> Result<Vec<u8>, CoreFault> {
    if let Some(k) = set.k_bytes() {
        return Ok(k.to_vec());
    }
    let mut k = Vec::new();
    for (column, value) in set.rows() {
        let next = k_value(value, |kind, word, text| {
            k_build(k.len() + text.len() + 32, |dst| {
                core_k::core_columns_write(&k, (*column).into(), true, kind, word, text, dst).unwrap()
            })
        })?;
        if let Some(next) = next {
            k = next;
        }
    }
    Ok(k)
}

pub type Intern<'a> = &'a mut dyn FnMut(&str) -> Result<Text, CoreFault>;

pub(crate) struct Staged {
    pub(crate) link: &'static Link,
    pub(crate) column: u16,
    pub(crate) value: Option<Value>,
    pub(crate) refused: bool,
}
pub(crate) struct Carried(pub(crate) Rc<dyn Set>);
impl core::fmt::Debug for Carried {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_list().entries(self.0.rows()).finish()
    }
}
impl super::properties::Part for Carried {
    fn bit(&self) -> u8 {
        2
    }
    fn bytes(&self) -> usize {
        self.0.bytes()
    }
    fn encode(&self, bytes: &mut Vec<u8>) {
        self.0.encode(bytes);
    }
    fn same(&self, other: &dyn super::properties::Part) -> bool {
        (other as &dyn core::any::Any)
            .downcast_ref::<Self>()
            .is_some_and(|rhs| Rc::ptr_eq(&self.0, &rhs.0) || self.0.same(&*rhs.0))
    }
}
pub(super) fn held(record: &super::properties::Retained) -> Option<Rc<dyn Set>> {
    record.part::<Carried>().map(|c| c.0.clone())
}
impl super::properties::Change for Staged {
    fn apply(&self, record: &mut super::properties::Retained) -> Result<(), CoreFault> {
        let mut set = held(record);
        (self.link.write)(&mut set, self.column, self.value.as_ref())?;
        let k = match &set {
            Some(s) => k_of(&**s)?,
            None => Vec::new(),
        };
        record.replace_columns(&k, set.map(|s| Rc::new(Carried(s)) as _))
    }
    fn refused(&self) -> Option<String> {
        self.refused.then(|| (self.link.line)(self.column))
    }
    fn column(&self) -> Option<(u16, Option<&Value>)> {
        Some((self.column, self.value.as_ref()))
    }
}

#[derive(Clone, Copy)]
pub struct Link {
    pub value: fn(&Link, Kind, Operand<'_>, Intern<'_>) -> Result<Value, CoreFault>,
    pub write: Write,
    pub number: fn(f64, &mut String),
    pub line: fn(u16) -> String,
    pub lines: fn(&crate::Turn<'_>, &mut Vec<String>),
}
pub type Write = fn(&mut Option<Rc<dyn Set>>, u16, Option<&Value>) -> Result<(), CoreFault>;

pub const fn link(number: fn(f64, &mut String)) -> Link {
    Link {
        value,
        write,
        number,
        line: |_| String::new(),
        lines: |turn, lines| turn.unset_lines(lines),
    }
}

fn value(
    link: &Link,
    kind: Kind,
    operand: Operand<'_>,
    intern: Intern<'_>,
) -> Result<Value, CoreFault> {
    let (tag, bits) = match operand {
        Operand::Text(_) => (0, 0),
        Operand::Bool(b) => (1, u64::from(b)),
        Operand::Level(n) => (2, u64::from(n)),
        Operand::Number(n) => (3, n.to_bits()),
        Operand::Other => (4, 0),
    };
    let mut word = [0u64; 1];
    match core_k::core_column_accept(kind as u32, tag, bits, &mut word).unwrap() {
        0 => Ok(match kind {
            Kind::Bool => Value::Bool(word[0] != 0),
            Kind::Int => Value::Int(word[0] as i64),
            Kind::Float => Value::Float(word[0]),
            Kind::Str => unreachable!(),
        }),
        256 => match operand {
            Operand::Text(s) => Ok(Value::Str(intern(s)?)),
            _ => unreachable!(),
        },
        257 => {
            let mut text = String::new();
            (link.number)(f64::from_bits(bits), &mut text);
            Ok(Value::Str(intern(&text)?))
        }
        8 => Err(CoreFault::TypeMismatch),
        status => panic!("K column value status {status}"),
    }
}

fn write(
    held: &mut Option<Rc<dyn Set>>,
    column: u16,
    value: Option<&Value>,
) -> Result<(), CoreFault> {
    let old = match held {
        Some(set) => k_of(&**set)?,
        None => Vec::new(),
    };
    let blank = Value::Bool(false);
    let built = k_value(value.unwrap_or(&blank), |kind, word, text| {
        k_build(old.len() + text.len() + 16, |dst| {
            core_k::core_columns_write(&old, column.into(), value.is_some(), kind, word, text, dst)
                .unwrap()
        })
    })?;
    let Some(k) = built else { return Ok(()) };
    if k.is_empty() {
        *held = None;
        return Ok(());
    }
    // The values K placed, each the written value or the one the old set held.
    let n = core_k::core_columns_count(&k).unwrap() as usize;
    let mut rows = Vec::new();
    rows.try_reserve_exact(n)?;
    let mut row = [0u64; 5];
    for i in 0..n {
        assert!(core_k::core_columns_row(&k, i as u32, &mut row).unwrap());
        let ordinal = row[0] as u16;
        let v = if ordinal == column {
            value.cloned()
        } else {
            held.as_ref().and_then(|s| s.get(ordinal).cloned())
        };
        rows.push((ordinal, v.expect("K placed a column the write and the set lack")));
    }
    *held = Some(Rc::new(Rows { k, rows }) as Rc<dyn Set>);
    Ok(())
}
