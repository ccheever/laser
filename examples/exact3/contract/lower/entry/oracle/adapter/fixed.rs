    fn fixed(&mut self, style: bool, value: &'static str) -> Code {
        let domain = style as u32;
        let v = match self.memo.read(domain, value) {
            (1, range) => return Code { offset: (range >> 32) as u32, len: range as u32 },
            (3, bits) => Value::Number(f64::from_bits(bits)),
            (0, _) => Value::str(value),
            _ => panic!("fixed binding"),
        };
        let code = self.b.constant(&v);
        self.memo.put(domain, value, ((code.offset as u64) << 32) | code.len as u64);
        code
    }

