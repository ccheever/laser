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
        let mut pixels = vec![0; 6240];
        match k::panel_picture(&mut self.0, source.as_bytes(), &mut pixels).unwrap() {
            0 => None,
            6240 => Some(Picture {
                width: 240,
                height: 26,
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
        loop {
            let n = k::panel_file(files.len() as u32, &mut path).unwrap();
            if n == 0 {
                break;
            }
            let file = self
                .root
                .join(std::str::from_utf8(&path[..n as usize]).unwrap());
            files.push(std::fs::read_to_string(file).unwrap_or_default());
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
        Ok(Value::record(vec![
            string(0),
            number(6),
            string(1),
            number(7),
            string(2),
            string(3),
            number(8),
            string(4),
            string(5),
        ]))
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
