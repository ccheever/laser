//! The document: every value in one flat table, where its place is its number.

use std::hash::RandomState;
use std::ops::Range;
use std::str;

use crate::object::{Member, Names, Object};
use crate::parse;

/// The number of a value: its place in [`Tree::values`].
pub type ValueId = u32;

/// The longest text that is read at once.
const MAX_TEXT: usize = 256 << 20;

/// Why something was refused. The numbers are what C callers get.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Reason {
    /// The text ends in the middle of a value.
    UnexpectedEnd = 1,
    /// A byte that can't stand where it stands.
    UnexpectedByte = 2,
    /// Something other than white space behind the value.
    TrailingBytes = 3,
    NotUtf8 = 4,
    ByteOrderMark = 5,
    BadNumber = 6,
    /// A control character in a string, which has to be escaped.
    ControlCharacter = 7,
    BadEscape = 8,
    /// A `\u` escape that is half of a surrogate pair.
    LoneSurrogate = 9,
    TooDeep = 10,
    /// A text of more than 256 MB.
    TooLong = 11,
    /// Changes have filled the document: it holds 4 GB of text, old values included.
    Full = 12,
    NotAnObject = 13,
    NoSuchMember = 14,
}

/// A stretch of a table that has fewer than 2^32 entries.
#[derive(Clone, Copy)]
pub struct Span {
    start: u32,
    len: u32,
}

impl Span {
    pub fn new(range: Range<usize>) -> Self {
        Span {
            start: narrow(range.start),
            len: narrow(range.len()),
        }
    }

    pub fn range(self) -> Range<usize> {
        let start = self.start as usize;
        start..start + self.len as usize
    }
}

/// A place in one of the document's tables as 32 bits. It always fits: [`Document::text`] has at
/// most `u32::MAX` bytes, and no other table has more entries than that has bytes.
pub fn narrow(n: usize) -> u32 {
    debug_assert!(u32::try_from(n).is_ok());
    n as u32
}

#[derive(Clone, Copy)]
pub enum Value {
    Null,
    False,
    True,
    /// As it was written, in [`Document::text`].
    Number(Span),
    /// Without quotes and escapes, in [`Document::text`].
    String(Span),
    /// In [`Tree::items`].
    Array(Span),
    /// A place in [`Tree::objects`].
    Object(u32),
}

/// The values, apart from the bytes of strings and numbers.
#[derive(Default)]
pub struct Tree {
    pub values: Vec<Value>,
    /// The items of all arrays, those of one array side by side.
    pub items: Vec<ValueId>,
    pub objects: Vec<Object>,
    pub hasher: RandomState,
}

pub struct Document {
    /// All texts that were read, one behind the other, with strings decoded where they stand.
    text: Vec<u8>,
    tree: Tree,
    root: ValueId,
}

impl Document {
    pub fn parse(text: &[u8]) -> Result<Self, Reason> {
        let mut document = Document {
            text: Vec::new(),
            tree: Tree::default(),
            root: 0,
        };
        document.root = document.read(text)?;
        Ok(document)
    }

    /// Adds the value that `text` stands for. If it is refused, the document is as before.
    fn read(&mut self, text: &[u8]) -> Result<ValueId, Reason> {
        if text.len() > MAX_TEXT {
            return Err(Reason::TooLong);
        }
        if text.starts_with(b"\xef\xbb\xbf") {
            return Err(Reason::ByteOrderMark);
        }
        if str::from_utf8(text).is_err() {
            return Err(Reason::NotUtf8);
        }
        let start = self.text.len();
        let (values, items, objects) = (
            self.tree.values.len(),
            self.tree.items.len(),
            self.tree.objects.len(),
        );
        self.text.extend_from_slice(text);
        self.tree.values.reserve(text.len() / 8 + 1);
        let value = parse::parse(&mut self.text, start, &mut self.tree);
        if value.is_err() {
            self.text.truncate(start);
            self.tree.values.truncate(values);
            self.tree.items.truncate(items);
            self.tree.objects.truncate(objects);
        }
        value
    }

    pub fn root(&self) -> ValueId {
        self.root
    }

    pub fn value(&self, v: ValueId) -> Option<Value> {
        self.tree.values.get(v as usize).copied()
    }

    pub fn bytes(&self, span: Span) -> &[u8] {
        &self.text[span.range()]
    }

    pub fn items(&self, span: Span) -> &[ValueId] {
        &self.tree.items[span.range()]
    }

    pub fn members(&self, object: u32) -> &[Member] {
        self.tree.objects[object as usize].members()
    }

    fn names(&self) -> Names<'_> {
        Names {
            text: &self.text,
            hasher: &self.tree.hasher,
        }
    }

    /// Items, members, or bytes of a string; 0 for everything else.
    pub fn len(&self, v: ValueId) -> u32 {
        match self.value(v) {
            Some(Value::String(span) | Value::Array(span)) => span.len,
            Some(Value::Object(object)) => narrow(self.members(object).len()),
            _ => 0,
        }
    }

    pub fn item(&self, v: ValueId, i: u32) -> Option<ValueId> {
        match self.value(v)? {
            Value::Array(span) => self.items(span).get(i as usize).copied(),
            Value::Object(object) => self.members(object).get(i as usize).map(|m| m.value),
            _ => None,
        }
    }

    pub fn find(&self, v: ValueId, name: &[u8]) -> Option<ValueId> {
        let Value::Object(object) = self.value(v)? else {
            return None;
        };
        self.tree.objects[object as usize].find(name, self.names())
    }

    /// Gives member `name` of the object `v` the value that `text` stands for.
    pub fn set(&mut self, v: ValueId, name: &[u8], text: &[u8]) -> Result<(), Reason> {
        let Some(Value::Object(object)) = self.value(v) else {
            return Err(Reason::NotAnObject);
        };
        if str::from_utf8(name).is_err() {
            return Err(Reason::NotUtf8);
        }
        if self.text.len() + text.len() + name.len() > u32::MAX as usize {
            return Err(Reason::Full);
        }
        let value = self.read(text)?;

        let start = self.text.len();
        self.text.extend_from_slice(name);
        let member = Member {
            name: Span::new(start..self.text.len()),
            value,
        };
        let names = Names {
            text: &self.text,
            hasher: &self.tree.hasher,
        };
        let is_new = self.tree.objects[object as usize].insert(member, names);
        if !is_new {
            self.text.truncate(start);
        }
        Ok(())
    }

    pub fn remove(&mut self, v: ValueId, name: &[u8]) -> Result<(), Reason> {
        let Some(Value::Object(object)) = self.value(v) else {
            return Err(Reason::NotAnObject);
        };
        let names = Names {
            text: &self.text,
            hasher: &self.tree.hasher,
        };
        let was_there = self.tree.objects[object as usize].remove(name, names);
        if was_there {
            Ok(())
        } else {
            Err(Reason::NoSuchMember)
        }
    }
}
