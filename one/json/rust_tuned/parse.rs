//! The parser: recursive descent over bytes that are known to be UTF-8.

use crate::document::{Reason, Span, Tree, Value, ValueId, narrow};
use crate::object::{Member, Names, Object};

/// So many arrays and objects may lie in each other. Also what bounds the recursion.
const MAX_DEPTH: usize = 512;

/// Reads the one value that `text` has from `start` to its end into `tree`. The text has to be
/// UTF-8. Strings are decoded where they stand, which works because no escape is shorter than
/// what it stands for.
pub fn parse(text: &mut [u8], start: usize, tree: &mut Tree) -> Result<ValueId, Reason> {
    let mut parser = Parser {
        text,
        at: start,
        tree,
        open_items: Vec::new(),
        open_members: Vec::new(),
    };
    parser.skip_space();
    let value = parser.value(0)?;
    parser.skip_space();
    if parser.peek().is_some() {
        return Err(Reason::TrailingBytes);
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a mut [u8],
    /// The next byte to read.
    at: usize,
    tree: &'a mut Tree,
    /// The items so far of all arrays that aren't closed yet, the innermost last.
    open_items: Vec<ValueId>,
    /// The same for the members of objects.
    open_members: Vec<Member>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.get(self.at).copied()
    }

    fn next(&mut self) -> Result<u8, Reason> {
        let byte = self.peek().ok_or(Reason::UnexpectedEnd)?;
        self.at += 1;
        Ok(byte)
    }

    /// Goes over `byte` if it comes next, and says whether it did.
    fn accept(&mut self, byte: u8) -> bool {
        let is_next = self.peek() == Some(byte);
        self.at += usize::from(is_next);
        is_next
    }

    fn expect(&mut self, byte: u8) -> Result<(), Reason> {
        if self.next()? == byte {
            Ok(())
        } else {
            Err(Reason::UnexpectedByte)
        }
    }

    fn skip_space(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.peek() {
            self.at += 1;
        }
    }

    /// Any value. Most are plain, and those don't pay for a recursive call.
    #[inline(always)]
    fn any(&mut self, depth: usize) -> Result<ValueId, Reason> {
        match self.peek() {
            Some(b'[' | b'{') => self.value(depth),
            _ => self.plain(),
        }
    }

    fn plain(&mut self) -> Result<ValueId, Reason> {
        let value = match self.peek().ok_or(Reason::UnexpectedEnd)? {
            b'"' => Value::String(self.string()?),
            b'-' | b'0'..=b'9' => Value::Number(self.number()?),
            b'n' => self.word(b"null", Value::Null)?,
            b'f' => self.word(b"false", Value::False)?,
            b't' => self.word(b"true", Value::True)?,
            _ => return Err(Reason::UnexpectedByte),
        };
        let id = narrow(self.tree.values.len());
        self.tree.values.push(value);
        Ok(id)
    }

    /// A value that has `depth` arrays and objects around it.
    fn value(&mut self, depth: usize) -> Result<ValueId, Reason> {
        let value = match self.peek().ok_or(Reason::UnexpectedEnd)? {
            b'"' => Value::String(self.string()?),
            b'-' | b'0'..=b'9' => Value::Number(self.number()?),
            b'[' => self.array(depth)?,
            b'{' => self.object(depth)?,
            b'n' => self.word(b"null", Value::Null)?,
            b'f' => self.word(b"false", Value::False)?,
            b't' => self.word(b"true", Value::True)?,
            _ => return Err(Reason::UnexpectedByte),
        };
        let id = narrow(self.tree.values.len());
        self.tree.values.push(value);
        Ok(id)
    }

    fn word(&mut self, word: &[u8], value: Value) -> Result<Value, Reason> {
        for &byte in word {
            self.expect(byte)?;
        }
        Ok(value)
    }

    fn array(&mut self, depth: usize) -> Result<Value, Reason> {
        if depth == MAX_DEPTH {
            return Err(Reason::TooDeep);
        }
        self.expect(b'[')?;
        self.skip_space();
        let first = self.open_items.len();
        if !self.accept(b']') {
            loop {
                self.skip_space();
                let item = self.any(depth + 1)?;
                self.open_items.push(item);
                self.skip_space();
                match self.next()? {
                    b',' => {}
                    b']' => break,
                    _ => return Err(Reason::UnexpectedByte),
                }
            }
        }
        let start = self.tree.items.len();
        self.tree.items.extend(self.open_items.drain(first..));
        Ok(Value::Array(Span::new(start..self.tree.items.len())))
    }

    fn object(&mut self, depth: usize) -> Result<Value, Reason> {
        if depth == MAX_DEPTH {
            return Err(Reason::TooDeep);
        }
        self.expect(b'{')?;
        self.skip_space();
        let first = self.open_members.len();
        if !self.accept(b'}') {
            loop {
                self.skip_space();
                let name = self.string()?;
                self.skip_space();
                self.expect(b':')?;
                self.skip_space();
                let value = self.any(depth + 1)?;
                self.open_members.push(Member { name, value });
                self.skip_space();
                match self.next()? {
                    b',' => {}
                    b'}' => break,
                    _ => return Err(Reason::UnexpectedByte),
                }
            }
        }
        let names = Names {
            text: self.text,
            hasher: &self.tree.hasher,
        };
        let mut object = Object::with_capacity(self.open_members.len() - first);
        for member in self.open_members.drain(first..) {
            object.insert(member, names);
        }
        object.shrink_to_fit(); // in case a name came twice
        let place = narrow(self.tree.objects.len());
        self.tree.objects.push(object);
        Ok(Value::Object(place))
    }

    fn number(&mut self) -> Result<Span, Reason> {
        let start = self.at;
        self.accept(b'-');
        if !self.accept(b'0') {
            self.digits()?;
        }
        if self.accept(b'.') {
            self.digits()?;
        }
        if self.accept(b'e') || self.accept(b'E') {
            if !self.accept(b'+') {
                self.accept(b'-');
            }
            self.digits()?;
        }
        Ok(Span::new(start..self.at))
    }

    /// One digit or more.
    fn digits(&mut self) -> Result<(), Reason> {
        let start = self.at;
        while let Some(b'0'..=b'9') = self.peek() {
            self.at += 1;
        }
        if self.at > start {
            Ok(())
        } else {
            Err(Reason::BadNumber)
        }
    }

    /// A string with its quotes. Gives the place of what it stands for.
    fn string(&mut self) -> Result<Span, Reason> {
        self.expect(b'"')?;
        let start = self.at;
        let mut end = start; // of what is decoded; never behind `at`
        loop {
            let run = self.at;
            let len = self.text[run..]
                .iter()
                .position(|&b| b < b' ' || b == b'"' || b == b'\\');
            self.at += len.ok_or(Reason::UnexpectedEnd)?;
            if end < run {
                self.text.copy_within(run..self.at, end);
            }
            end += self.at - run;
            match self.next()? {
                b'"' => return Ok(Span::new(start..end)),
                b'\\' => {
                    let char = self.escape()?;
                    end += char.encode_utf8(&mut self.text[end..]).len();
                }
                _ => return Err(Reason::ControlCharacter),
            }
        }
    }

    /// What comes after a backslash.
    fn escape(&mut self) -> Result<char, Reason> {
        match self.next()? {
            byte @ (b'"' | b'\\' | b'/') => Ok(char::from(byte)),
            b'b' => Ok('\x08'),
            b'f' => Ok('\x0c'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.unicode_escape(),
            _ => Err(Reason::BadEscape),
        }
    }

    /// What comes after `\u`: four hex digits, and for characters beyond 16 bits a second escape.
    fn unicode_escape(&mut self) -> Result<char, Reason> {
        let first = self.hex4()?;
        let is_half = (0xd800..0xdc00).contains(&first);
        let second = if is_half && self.text[self.at..].starts_with(b"\\u") {
            self.at += 2;
            Some(self.hex4()?)
        } else {
            None
        };
        match char::decode_utf16([first].into_iter().chain(second)).next() {
            Some(Ok(char)) => Ok(char),
            _ => Err(Reason::LoneSurrogate),
        }
    }

    fn hex4(&mut self) -> Result<u16, Reason> {
        let mut code = 0;
        for _ in 0..4 {
            let digit = char::from(self.next()?)
                .to_digit(16)
                .ok_or(Reason::BadEscape)?;
            code = code << 4 | digit as u16;
        }
        Ok(code)
    }
}
