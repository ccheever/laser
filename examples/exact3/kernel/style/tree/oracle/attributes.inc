// Property strings have the same lifetime as their K value slots.
// A Rust projection is needed only for a public &PropList loan.
#[derive(Debug, Clone, Default)]
struct Attributes {
    list: k::KsPropList,
    keys: Vec<k::KsPropEntry>,
    values: Vec<k::KsPropValue>,
    text: Vec<Option<smol_str::SmolStr>>,
    public: OnceLock<PropList>,
}

impl Attributes {
    fn set(&mut self, id: PropId, value: &PropValue) {
        let (tag, bits, text) = match value {
            PropValue::Str(s) => (0, s.len() as u64, Some(s.clone())),
            PropValue::Bool(b) => (1, u64::from(*b), None),
            PropValue::Int(i) => (2, *i as u64, None),
            PropValue::Float(f) => (3, f.to_bits(), None),
        };
        if self.keys.len() == self.list.count as usize {
            self.keys.push(k::KsPropEntry::default());
            self.values.push(k::KsPropValue::default());
            self.text.push(None);
        }
        let slot = k::ks_tree_store(
            &mut self.list, &mut self.keys, &mut self.values, id as u32,
            &k::KsPropValue { tag, bits, text: 0 },
        ).unwrap();
        self.text[slot.checked_sub(1).unwrap() as usize] = text;
        self.public.take();
    }

    fn get(&self, id: PropId) -> Option<k::KsPropValue> {
        let value = k::ks_tree_prop(self.list, &self.keys, &self.values, id as u32).unwrap();
        (value.tag != 4).then_some(value)
    }

    fn str(&self, id: PropId) -> Option<&str> {
        let value = self.get(id)?;
        if value.tag != 0 { return None; }
        self.text[value.text as usize].as_deref()
    }

    fn bool(&self, id: PropId) -> Option<bool> {
        let value = self.get(id)?;
        (value.tag == 1).then_some(value.bits != 0)
    }

    fn borrow(&self) -> &PropList {
        self.public.get_or_init(|| {
            let mut props = PropList::new();
            for entry in &self.keys[..self.list.count as usize] {
                let key = PropId::ALL.iter().copied().find(|&id| id as u32 == entry.id).unwrap();
                let v = self.values[entry.value as usize];
                let value = match v.tag {
                    0 => PropValue::Str(self.text[v.text as usize].clone().unwrap()),
                    1 => PropValue::Bool(v.bits != 0),
                    2 => PropValue::Int(v.bits as i64),
                    3 => PropValue::Float(f64::from_bits(v.bits)),
                    _ => unreachable!(),
                };
                props.set(key, value);
            }
            props
        })
    }
}
