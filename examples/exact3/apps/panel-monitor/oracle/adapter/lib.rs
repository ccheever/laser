mod k {
    include!(env!("K_ABI"));
}
pub mod flipper;
use exact_linux::{Answer, Calls, Picture};
use exact_plan::Value;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub const PLAN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/panel.plan"));
pub struct Machine {
    pub root: PathBuf,
    pub history: Rc<RefCell<History>>,
}
pub struct History([u64; 243]);
impl Default for History {
    fn default() -> Self {
        Self([0; 243])
    }
}
impl History {
    pub fn picture(&mut self, source: &str) -> Option<Picture> {
        // A zero-length loan tests demand without consuming the dirty bit.
        if k::panel_picture(&mut self.0, source.as_bytes(), &mut []).unwrap() == 0 {
            return None;
        }
        let shape = k::panel_dimensions().unwrap();
        let (width, height) = (shape >> 16, shape & 65535);
        let mut pixels = vec![0; (width * height) as usize];
        match k::panel_picture(&mut self.0, source.as_bytes(), &mut pixels).unwrap() {
            0 => None,
            n if n == pixels.len() as i64 => Some(Picture {
                width,
                height,
                pixels,
            }),
            _ => panic!("invalid graph storage"),
        }
    }
}
impl Machine {
    fn stats(&self) -> Result<Value, String> {
        let mut path = [0; 48];
        let mut files = Vec::new();
        let mut index = 0;
        loop {
            let n = k::panel_file(index, &mut path).unwrap();
            if n == 0 {
                break;
            }
            let file = self
                .root
                .join(std::str::from_utf8(&path[..n as usize]).unwrap());
            let value = std::fs::read_to_string(file);
            let completion = k::panel_read(index, value.is_ok()).unwrap();
            index = completion & 255;
            assert_eq!(index as usize, files.len() + 1);
            files.push(if completion & 256 != 0 {
                String::new()
            } else {
                value.unwrap()
            });
        }
        let mut buf = vec![0; files.iter().map(String::len).sum::<usize>() + 1024];
        let mut fields = [0; 9];
        let f = |i: usize| files[i].as_bytes();
        if !k::panel_stats(
            f(0),
            f(1),
            f(2),
            f(3),
            f(4),
            f(5),
            f(6),
            &mut self.history.borrow_mut().0,
            &mut buf,
            &mut fields,
        )
        .unwrap()
        {
            return Err("invalid stats storage".into());
        }
        let string = |i: usize| {
            let start = if i == 0 { 0 } else { fields[i - 1] as usize };
            Value::str(std::str::from_utf8(&buf[start..fields[i] as usize]).unwrap())
        };
        let number = |i: usize| Value::Number(f64::from_bits(fields[i]));
        let record = (0..fields.len())
            .map(|index| {
                let slot = k::panel_slot(index as u32).unwrap() as usize;
                if slot < 6 {
                    string(slot)
                } else {
                    number(slot)
                }
            })
            .collect();
        Ok(Value::record(record))
    }
}
impl Calls for Machine {
    fn call(&mut self, s: &str, _: &[Value], answer: Answer) {
        let mut text = vec![0; 64 + s.len()];
        let n = k::panel_call(s.as_bytes(), &mut text).unwrap();
        answer.give(if n == 0 {
            self.stats()
        } else {
            Err(String::from_utf8(text[..n as usize].to_vec()).unwrap())
        })
    }
}
