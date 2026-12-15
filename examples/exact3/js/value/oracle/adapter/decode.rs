use crate::{
    Shape,
    bridge::*,
    k,
    parse::{Error, received},
    transfer,
};
use exact_plan::Value;
use std::cell::RefCell;

#[cfg(test)]
thread_local!(static COLLIDE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

pub fn from_json_text(text: &str, ty: &Shape) -> Result<Value, String> {
    from_text(text, ty)
}

pub struct Reply {
    pub fields: serde_json::Value,
    pub value: Result<Value, String>,
}

pub fn reply_from_json_text(text: &str, ty: &Shape) -> Result<Reply, Error> {
    reply_from_json_slice(text.as_bytes(), ty)
}
pub fn reply_from_json_slice(s: &[u8], ty: &Shape) -> Result<Reply, Error> {
    Rows::default().reply(s, ty)
}
pub fn reply_reusing(text: &str, ty: &Shape, rows: &RefCell<Rows>) -> Result<Reply, Error> {
    rows.borrow_mut().reply(text.as_bytes(), ty)
}

#[derive(Default)]
pub struct Rows {
    image: Vec<u8>,
    handles: Vec<Value>,
}

impl Rows {
    pub fn len(&self) -> usize {
        k::jv_held(&self.image).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn reply(&mut self, s: &[u8], ty: &Shape) -> Result<Reply, Error> {
        #[cfg(test)]
        let collide = COLLIDE.with(|c| c.get());
        #[cfg(not(test))]
        let collide = false;
        let (spec, ids) = addresses(ty);
        let result =
            call(|dst| k::jv_session(&spec, &ids, s, &self.image, collide, dst).unwrap()).unwrap();
        let mut p = &result[..];
        let tag = take(&mut p, 1)[0];
        if tag != 0 {
            let err = received(tag, long(&mut p) as usize, long(&mut p) as usize);
            assert_eq!(take(&mut p, 1), [0]);
            *self = Self::default();
            return Err(err);
        }
        let next = match take(&mut p, 1)[0] {
            1 => None,
            2 => {
                for _ in 0..word(&mut p) {
                    self.handles.push(unmarshal(&mut p));
                }
                let handles = (0..word(&mut p))
                    .map(|_| self.handles[word(&mut p)].clone())
                    .collect();
                let image = bytes(&mut p).to_vec();
                Some(Self { image, handles })
            }
            _ => unreachable!(),
        };
        let tag = take(&mut p, 1)[0];
        let fields = transfer::receive(&mut p, tag).into();
        let value = match take(&mut p, 1)[0] {
            0 => Ok(resolve(&mut p, &self.handles)),
            1 => Err(String::from_utf8(p.to_vec()).unwrap()),
            _ => unreachable!(),
        };
        if let Some(next) = next {
            *self = next;
        }
        Ok(Reply { fields, value })
    }
}
