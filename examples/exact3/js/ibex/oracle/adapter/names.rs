use crate::k;

// Rust lends initialized backing memory and owns opaque Shape handles.
// K writes the byte pool, sorted descriptors and stable value indices.
pub(crate) struct Names<T> {
    rows: Vec<k::IbxName>,
    pool: Vec<u8>,
    values: Vec<T>,
}

enum Position {
    Found(usize),
    Vacant(u32),
}

impl<T> Default for Names<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            pool: Vec::new(),
            values: Vec::new(),
        }
    }
}

impl<T> Names<T> {
    fn position(&self, key: &str) -> Result<Position, String> {
        u32::try_from(key.len()).map_err(|_| "source name exceeds K slice length")?;
        let position = k::ibx_name_find(&self.rows, &self.pool, key.as_bytes()).unwrap();
        Ok(match u32::try_from(position) {
            Ok(i) => Position::Vacant(i),
            Err(_) => Position::Found(usize::try_from(position - (1 << 32)).expect("K name slot")),
        })
    }

    pub(crate) fn get(&self, key: &str) -> Option<&T> {
        match self.position(key).ok()? {
            Position::Found(slot) => Some(&self.values[slot]),
            Position::Vacant(_) => None,
        }
    }

    pub(crate) fn insert(&mut self, key: String, value: T) -> Result<(), String> {
        let at = match self.position(&key)? {
            Position::Found(slot) => {
                self.values[slot] = value;
                return Ok(());
            }
            Position::Vacant(at) => at,
        };
        let end = self
            .pool
            .len()
            .checked_add(key.len())
            .and_then(|n| u32::try_from(n).ok())
            .ok_or("name pool exceeds K slice length")?;
        if self.rows.len() >= u32::MAX as usize {
            return Err("name table exceeds K row count".into());
        }
        self.rows.push(k::IbxName::default());
        self.pool.resize(end as usize, 0);
        let slot = k::ibx_name_add(&mut self.rows, &mut self.pool, key.as_bytes(), at).unwrap();
        assert_eq!(slot as usize, self.values.len());
        self.values.push(value);
        Ok(())
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &str> {
        self.rows.iter().map(|row| {
            let start = row.at as usize;
            std::str::from_utf8(&self.pool[start..start + row.size as usize]).unwrap()
        })
    }
}
