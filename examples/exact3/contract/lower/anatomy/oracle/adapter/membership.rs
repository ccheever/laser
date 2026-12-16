// All handles borrow the same file. Names are interned once across every
// column, including the empty string. No identity uses the absent handle.
#[derive(Default)]
struct AnatomyNames<'a> {
    keys: std::collections::HashMap<&'a str, u32>,
    strings: Vec<&'a str>,
    text: Vec<u8>,
    ends: Vec<u32>,
    packages: Vec<u32>,
    exports: Vec<u32>,
    names: Vec<u32>,
    identities: Vec<u32>,
    slots: Vec<u8>,
    parts: Vec<u8>,
}

impl<'a> AnatomyNames<'a> {
    fn intern(&mut self, s: &'a str) -> u32 {
        if let Some(&id) = self.keys.get(s) {
            return id;
        }
        let id = u32::try_from(self.strings.len()).unwrap();
        self.keys.insert(s, id);
        self.strings.push(s);
        self.text.extend_from_slice(s.as_bytes());
        self.ends.push(u32::try_from(self.text.len()).unwrap());
        id
    }

    fn new(file: &'a File, components: &'a [Component]) -> Self {
        let mut table = Self::default();
        for p in &file.library_packages {
            let id = table.intern(p);
            table.packages.push(id);
        }
        for e in &file.library {
            let id = table.intern(e);
            table.exports.push(id);
        }
        for c in components {
            let name = table.intern(&c.name);
            let identity = c.params.identity.as_deref().map_or(u32::MAX, |s| table.intern(s));
            table.names.push(name);
            table.identities.push(identity);
            table.slots.push(u8::from(c.slot));
            table.parts.push(u8::from(!c.anatomy.is_empty()));
        }
        table
    }
}
