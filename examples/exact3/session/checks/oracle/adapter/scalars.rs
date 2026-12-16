// Borrow one public field at a time. K emits the complete packet,
// including widths, numeric representations and key framing.
use super::{k, Body, Value};

#[derive(Default)]
pub(super) struct Packet {
    bytes: Vec<u8>,
    cursor: u32,
}

impl Packet {
    fn field(&mut self, tag: u32, text: &[u8], count: usize, scale: i64, bits: u64) {
        let row = k::SesBody {
            tag,
            first: self.cursor,
            count: count.try_into().unwrap(),
            scale,
        };
        loop {
            let end = k::ses_checks_field(&row, text, bits, &mut self.bytes).unwrap();
            if end != -1 {
                assert!(end > i64::from(self.cursor));
                self.cursor = end.try_into().unwrap();
                return;
            }
            let n = k::ses_checks_grow(self.bytes.len().try_into().unwrap(), u32::MAX).unwrap();
            assert_ne!(n, 0);
            self.bytes.resize(n as usize, 0);
        }
    }

    fn external(&mut self, value: &Value) {
        match value {
            Value::Null => self.field(0, &[], 0, 0, 0),
            Value::Bool(false) => self.field(1, &[], 0, 0, 0),
            Value::Bool(true) => self.field(2, &[], 0, 0, 0),
            Value::String(s) => self.field(3, s.as_bytes(), 0, 0, 0),
            Value::Number(n) => {
                let (tag, bits) = if let Some(v) = n.as_u64() {
                    (7, v)
                } else if let Some(v) = n.as_i64() {
                    (8, v as u64)
                } else {
                    (9, n.as_f64().unwrap().to_bits())
                };
                self.field(tag, &[], 0, 0, bits);
            }
            Value::Array(values) => {
                self.field(10, &[], values.len(), 0, 0);
                for item in values {
                    self.external(item);
                }
            }
            Value::Object(entries) => {
                self.field(11, &[], entries.len(), 0, 0);
                for (key, item) in entries {
                    self.field(12, key.as_bytes(), 0, 0, 0);
                    self.external(item);
                }
            }
        }
    }

    fn body(&mut self, value: &Body) {
        match value {
            Body::Scalar(v) => self.external(v),
            Body::Number(s, scale) => self.field(4, s.as_bytes(), 0, *scale, 0),
            Body::Array(items) => {
                self.field(5, &[], items.len(), 0, 0);
                for item in items {
                    self.body(item);
                }
            }
            Body::Object(entries) => {
                self.field(6, &[], entries.len(), 0, 0);
                for (key, item) in entries {
                    self.field(12, key.as_bytes(), 0, 0, 0);
                    self.body(item);
                }
            }
        }
    }
}

pub(super) fn pack(value: &Body) -> Vec<u8> {
    let mut packet = Packet::default();
    packet.body(value);
    packet.bytes.truncate(packet.cursor as usize);
    packet.bytes
}
