include!(concat!(env!("K_ABI"), "/style.rs"));
use ffi::StyleCell as Cell;
use serde_json::value::RawValue;

#[derive(Default)]
struct Buffer {
    rows: Vec<Cell>,
    text: Vec<u8>,
    pos: usize,
}
fn cell(tag: u32, count: usize, value: u64) -> Cell {
    Cell {
        tag,
        count: count.try_into().unwrap(),
        value,
        start: 0,
        size: 0,
    }
}
impl Buffer {
    fn take(&mut self) -> Cell {
        let row = self.rows[self.pos];
        self.pos += 1;
        row
    }
    fn encode(self) -> Result<Box<RawValue>, &'static str> {
        let mut bytes = vec![0; 128 * self.rows.len() + 6 * self.text.len() + 32];
        let n = ffi::style_pack(
            &self.rows,
            self.rows.len().try_into().unwrap(),
            &self.text,
            &mut vec![0; 2 * self.rows.len()],
            &mut bytes,
        )
        .unwrap();
        if n == 0 {
            return Err("style encoding failed");
        }
        bytes.truncate(n as usize);
        RawValue::from_string(String::from_utf8(bytes).unwrap()).map_err(|_| "invalid style output")
    }
    fn decode(root: u32, s: &[u8]) -> Result<Self, &'static str> {
        let capacity = 8 * s.len() + 128;
        let mut data = Self {
            rows: vec![cell(0, 0, 0); s.len() + 2],
            text: vec![0; s.len()],
            pos: 0,
        };
        let n = ffi::style_unpack(
            root,
            s,
            &mut vec![0; capacity],
            &mut vec![0; 4 * capacity + 4],
            &mut vec![0; capacity],
            &mut data.rows,
            &mut data.text,
        )
        .unwrap();
        if n == 0 {
            return Err("invalid style record");
        }
        data.rows.truncate(n as usize);
        Ok(data)
    }
}
trait Project: Sized {
    fn put(&self, b: &mut Buffer);
    fn get(b: &mut Buffer) -> Self;
}
impl Project for String {
    fn put(&self, b: &mut Buffer) {
        let mut c = cell(17, 0, 0);
        c.start = b.text.len().try_into().unwrap();
        c.size = self.len().try_into().unwrap();
        b.text.extend_from_slice(self.as_bytes());
        b.rows.push(c);
    }
    fn get(b: &mut Buffer) -> Self {
        let c = b.take();
        let i = c.start as usize;
        String::from_utf8(b.text[i..i + c.size as usize].to_vec()).unwrap()
    }
}
impl<T: Project> Project for Vec<T> {
    fn put(&self, b: &mut Buffer) {
        b.rows.push(cell(0, self.len(), 0));
        for v in self {
            v.put(b)
        }
    }
    fn get(b: &mut Buffer) -> Self {
        (0..b.take().count).map(|_| T::get(b)).collect()
    }
}
impl<T: Project> Project for Option<T> {
    fn put(&self, b: &mut Buffer) {
        match self {
            Some(v) => v.put(b),
            None => b.rows.push(cell(20, 0, 0)),
        }
    }
    fn get(b: &mut Buffer) -> Self {
        if b.rows[b.pos].tag == 20 {
            b.take();
            None
        } else {
            Some(T::get(b))
        }
    }
}
impl<T: Project> Project for Box<T> {
    fn put(&self, b: &mut Buffer) {
        (**self).put(b)
    }
    fn get(b: &mut Buffer) -> Self {
        Box::new(T::get(b))
    }
}
impl Project for bool {
    fn put(&self, b: &mut Buffer) {
        b.rows.push(cell(19, 0, *self as u64))
    }
    fn get(b: &mut Buffer) -> Self {
        b.take().value != 0
    }
}
macro_rules! unsigned {
    ($ty:ty) => {
        impl Project for $ty {
            fn put(&self, b: &mut Buffer) {
                b.rows.push(cell(18, 0, *self as u64))
            }
            fn get(b: &mut Buffer) -> Self {
                b.take().value.try_into().unwrap()
            }
        }
    };
}
unsigned!(usize);
unsigned!(u32);
