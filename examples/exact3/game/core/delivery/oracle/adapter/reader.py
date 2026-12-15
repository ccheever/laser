"""Install a safe alternate byte source only in the integrated scratch tree.

Core owns the ABI module. Data still forbids unsafe code. The function pointer
is local to the Rust adapter and never passes through the K interface.
"""
from pathlib import Path
import sys

src = Path(sys.argv[1]) / 'integrated/game/data/src'
file = src / 'codec.rs'
s = file.read_text()


def replace(before, after, count=1):
    global s
    assert s.count(before) == count, before
    s = s.replace(before, after)


reader = "pub struct Reader<'a> {"
signature = 'fn(&[u8], &mut usize, u32, u64) -> Result<u64, DecodeError>'
replace(reader, reader + f'\n    delivery_read: Option<{signature}>,')
replace('            bytes,\n            at: 0,',
        '            bytes,\n            delivery_read: None,\n            at: 0,', 2)
replace('            wire: self.wire,', '''            wire: self.wire,
            delivery_read: self.delivery_read,''')
header = "impl<'a> Reader<'a> {"
replace(header, header + '''
    #[doc(hidden)]
    pub fn delivery(bytes: &'a [u8], read: SIGNATURE) -> Self {
        let mut r = Self::new(bytes);
        r.delivery_read = Some(read);
        r
    }

    pub(crate) fn field(&mut self, op: u32, arg: u64) -> Option<Result<u64, DecodeError>> {
        self.delivery_read.map(|read| read(self.bytes, &mut self.at, op, arg))
    }

    pub(crate) fn span(&mut self, op: u32, arg: u64) -> Option<Result<&'a [u8], DecodeError>> {
        self.field(op, arg).map(|n| n.map(|n| &self.bytes[self.at-n as usize..self.at]))
    }
'''.replace('SIGNATURE', signature))

raw = '            let raw = self.take(std::mem::size_of::<$ty>())?;'
replace(raw, '''            let op = match stringify!($ty) {
                "u8" => 1, "u16" => 2, "u32" => 3, "u64" => 4,
                "i8" => 5, "i16" => 6, "i32" => 7, "i64" => 8,
                _ => unreachable!(),
            };
            if let Some(bits) = self.field(op, 0) { return bits.map(|b| b as $ty); }
''' + raw)


def route(method, branch):
    start = s.index('    pub fn ' + method + '(', s.index(header))
    line = s[start:s.index('\n', start)]
    replace(line, line + '\n        ' + branch)


for name, op, project in [('bool', 0, '|b| b != 0'), ('f32', 9, '|b| f32::from_bits(b as u32)'),
                          ('f64', 10, 'f64::from_bits'), ('len', 12, '|n| n as usize'),
                          ('count', 13, '|n| n as usize')]:
    route(name, f'if let Some(v) = self.field({op}, 0) {{ return v.map({project}); }}')
route('take', 'if let Some(v) = self.span(11, n as u64) { return v; }')
route('bytes', 'if let Some(v) = self.span(14, 0) { return v; }')
route('str', '''if let Some(v) = self.span(15, 0) {
            return v.map(|b| std::str::from_utf8(b).expect("K validated UTF-8"));
        }''')
replace('            bytes: self.bytes()?,',
        '            bytes: match self.span(16, 0) { Some(v) => v?, None => self.bytes()? },')
route('finish', '''if let Some(read) = self.delivery_read {
            let mut at = self.at;
            return read(self.bytes, &mut at, 17, 0).map(drop);
        }''')
file.write_text(s)

file = src / 'fixed.rs'
s = file.read_text()
replace('        Self::new(r.str()?)', '''        if let Some(v) = r.span(19, N as u64) {
            let text = v?;
            let mut bytes = [0; N];
            bytes[..text.len()].copy_from_slice(text);
            return Ok(Self { len: text.len() as u8, bytes });
        }
        Self::new(r.str()?)''')
replace('''        let len = r.u32()? as usize;
        if len > N {
            return Err(DecodeError::TooLong { capacity: N, len });
        }''', '''        let len = if let Some(v) = r.field(18, N as u64) {
            v? as usize
        } else {
            let len = r.u32()? as usize;
            if len > N {
                return Err(DecodeError::TooLong { capacity: N, len });
            }
            len
        };''', 2)
file.write_text(s)

file = src / 'lib.rs'
s = file.read_text()
replace('        if r.position() == at {', '''        if let Some(v) = r.field(20, at as u64) {
            v?;
        } else if r.position() == at {''')
file.write_text(s)
