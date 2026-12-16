// K owns the key arena, order, search, slot allocation and replacement.
// These buffers are loans. Value slots hold the Rust report projection.
pub(super) struct Index<T> {
    rows: Vec<u64>,
    text: Vec<u8>,
    values: Vec<Option<T>>,
}

impl<T> Default for Index<T> {
    fn default() -> Self {
        Self { rows: vec![0; 2], text: Vec::new(), values: Vec::new() }
    }
}

impl<T> Index<T> {
    fn len(&self) -> usize { self.rows[0] as usize }

    fn get(&self, key: &str) -> Option<&T> {
        let slot = k::lo_checks_find(&self.rows,&self.text,key.as_bytes()).unwrap();
        if slot == u64::from(u32::MAX) { return None; }
        self.values[slot as usize].as_ref()
    }

    fn insert(&mut self, key: &[u8], value: T) {
        let slot=self.intern(key);
        if slot == self.values.len() { self.values.push(None); }
        self.values[slot]=Some(value);
    }

    pub(super) fn intern(&mut self, key: &[u8]) -> usize {
        loop {
            let r = k::lo_checks_insert(&mut self.rows,&mut self.text,key).unwrap();
            let size = r as u32 as usize;
            match r>>62 {
                2 => self.rows.resize(size.max(self.rows.len()*2),0),
                1 => self.text.resize(size.max(self.text.len()*2),0),
                0 => return size,
                _ => panic!("invalid cache index"),
            }
        }
    }

    fn ordered(&self) -> impl Iterator<Item=(&[u8],usize)> {
        self.rows[2..2+2*self.len()].chunks_exact(2).map(|pair| {
            let start=(pair[0]>>32) as usize;
            (&self.text[start..start+pair[0] as u32 as usize],pair[1] as usize)
        })
    }

    fn extend(&mut self, mut other: Self) {
        let mut values=std::mem::take(&mut other.values);
        for (key,slot) in other.ordered() {
            self.insert(key,values[slot].take().unwrap());
        }
    }
}

type Pack=Index<CheckReport>;
impl serde::Serialize for Pack {
    fn serialize<S: serde::Serializer>(&self, serializer:S) -> Result<S::Ok,S::Error> {
        use serde::ser::SerializeMap;
        let mut map=serializer.serialize_map(Some(self.len()))?;
        for (key,slot) in self.ordered() {
            map.serialize_entry(std::str::from_utf8(key).unwrap(),self.values[slot].as_ref().unwrap())?;
        }
        map.end()
    }
}

impl<'de> serde::Deserialize<'de> for Pack {
    fn deserialize<D: serde::Deserializer<'de>>(d:D) -> Result<Self,D::Error> {
        struct Reader;
        impl<'de> serde::de::Visitor<'de> for Reader {
            type Value=Pack;
            fn expecting(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a map")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(self, mut input:A) -> Result<Pack,A::Error> {
                let mut pack=Pack::default();
                while let Some((name,value))=input.next_entry::<String,CheckReport>()? {
                    pack.insert(name.as_bytes(),value);
                }
                Ok(pack)
            }
        }
        d.deserialize_map(Reader)
    }
}
