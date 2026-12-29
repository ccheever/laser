//! Writing values as JSON without spaces.

use std::slice;

use crate::document::{Document, Value, ValueId};
use crate::object::Member;

/// An array or object that isn't written to its end, with what is still to come.
enum Open<'a> {
    Array(slice::Iter<'a, ValueId>),
    Object(slice::Iter<'a, Member>),
}

impl Document {
    /// Appends the value to `out`; nothing if there is none with this number.
    ///
    /// Not recursive, because `set` can put values into each other to any depth.
    pub fn write(&self, v: ValueId, out: &mut Vec<u8>) {
        let mut open = Vec::new();
        open.extend(self.write_start(v, out));
        while let Some(innermost) = open.last_mut() {
            let next = match innermost {
                Open::Array(items) => items.next().map(|&item| {
                    write_comma(out);
                    item
                }),
                Open::Object(members) => members.next().map(|member| {
                    write_comma(out);
                    write_string(self.bytes(member.name), out);
                    out.push(b':');
                    member.value
                }),
            };
            match (next, innermost) {
                (Some(value), _) => open.extend(self.write_start(value, out)),
                (None, Open::Array(_)) => {
                    out.push(b']');
                    open.pop();
                }
                (None, Open::Object(_)) => {
                    out.push(b'}');
                    open.pop();
                }
            }
        }
    }

    /// Writes a simple value, or the bracket of an array or object, which is then open.
    fn write_start(&self, v: ValueId, out: &mut Vec<u8>) -> Option<Open<'_>> {
        match self.value(v)? {
            Value::Null => out.extend_from_slice(b"null"),
            Value::False => out.extend_from_slice(b"false"),
            Value::True => out.extend_from_slice(b"true"),
            Value::Number(span) => out.extend_from_slice(self.bytes(span)),
            Value::String(span) => write_string(self.bytes(span), out),
            Value::Array(span) => {
                out.push(b'[');
                return Some(Open::Array(self.items(span).iter()));
            }
            Value::Object(object) => {
                out.push(b'{');
                return Some(Open::Object(self.members(object).iter()));
            }
        }
        None
    }
}

/// Goes before every item and member. Only the first has a bracket before it.
fn write_comma(out: &mut Vec<u8>) {
    if !matches!(out.last(), Some(b'[' | b'{')) {
        out.push(b',');
    }
}

fn write_string(string: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    let mut rest = string;
    while let Some(at) = rest
        .iter()
        .position(|&b| b < b' ' || b == b'"' || b == b'\\')
    {
        out.extend_from_slice(&rest[..at]);
        write_escape(rest[at], out);
        rest = &rest[at + 1..];
    }
    out.extend_from_slice(rest);
    out.push(b'"');
}

fn write_escape(byte: u8, out: &mut Vec<u8>) {
    let short = match byte {
        b'"' | b'\\' => byte,
        b'\x08' => b'b',
        b'\t' => b't',
        b'\n' => b'n',
        b'\x0c' => b'f',
        b'\r' => b'r',
        _ => {
            let digit = |n: u8| b"0123456789abcdef"[usize::from(n)];
            out.extend_from_slice(&[b'\\', b'u', b'0', b'0', digit(byte >> 4), digit(byte & 15)]);
            return;
        }
    };
    out.extend_from_slice(&[b'\\', short]);
}
