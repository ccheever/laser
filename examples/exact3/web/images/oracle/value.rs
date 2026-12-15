    fn resource(&mut self, rid: u32, data: &[u8]) {
        if let Ok(v) = Value::from_bytes(data) {
            self.value(rid, &v, 0)
        }
    }
    fn value(&mut self, rid: u32, value: &Value, path: u32) {
        match value {
            Value::Option(Some(inner)) => self.value(rid, inner, path),
            Value::List(items) => {
                for item in items.iter() {
                    self.value(rid, item, path)
                }
            }
            Value::Record(fields) => {
                for (index, item) in fields.iter().enumerate() {
                    let child = self.push([14, path, index as u32, 0, 0, 0, 0, 0]);
                    self.value(rid, item, child)
                }
            }
            _ => {
                if let Some(s) = value.as_str() {
                    let (off, len) = self.string(s);
                    self.push([13, rid, off, len, path, 0, 0, 0]);
                }
            }
        }
    }
