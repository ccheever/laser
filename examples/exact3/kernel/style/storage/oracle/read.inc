    fn storage_word(&self, id:StyleId) -> (u32,bool) {
        match id {
            /* input */
            _ => (0,true),
        }
    }
    pub fn get(&self, id: StyleId) -> RowValue<'_> {
        let (raw,present) = self.storage_word(id);
        let row=laser_style::ks_style_props_get(id.bit(),raw,present).unwrap();
        match row.tag {
            29 => return RowValue::Number(f64::from_bits(row.bits)),
            32 if !present => return RowValue::Enum(["currentcolor","auto"][row.bits as usize]),
            0..=36 => (),
            _ => unreachable!(),
        }
        match StyleId::from_bit(row.payload).unwrap() {
            /* typed */
            _ => unreachable!(),
        }
    }
