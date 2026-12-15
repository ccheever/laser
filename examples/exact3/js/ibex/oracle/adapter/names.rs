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
        self.add(&key, value, at).map(|_| ())
    }

    fn add(&mut self, key: &str, value: T, at: u32) -> Result<usize, String> {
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
        Ok(slot as usize)
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &str> {
        self.rows.iter().map(|row| {
            let start = row.at as usize;
            std::str::from_utf8(&self.pool[start..start + row.size as usize]).unwrap()
        })
    }
}

impl<T> Names<T> {
    pub(crate) fn get_mut(&mut self, key: &str) -> Option<&mut T> {
        match self.position(key).ok()? {
            Position::Found(slot) => Some(&mut self.values[slot]),
            Position::Vacant(_) => None,
        }
    }

    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.values.iter_mut()
    }

    pub(crate) fn clear(&mut self) {
        self.rows.clear();
        self.pool.clear();
        self.values.clear();
    }
}

impl<T: Default> Names<T> {
    pub(crate) fn account(&mut self, key: &str) -> &mut T {
        let slot = match self.position(key).expect("K ledger key") {
            Position::Found(slot) => slot,
            Position::Vacant(at) => self.add(key, T::default(), at).expect("K ledger storage"),
        };
        &mut self.values[slot]
    }
}

impl<T> Names<T> {
    pub(crate) fn into_entries(self) -> impl Iterator<Item = (String, T)> {
        let Self { rows, pool, values } = self;
        let mut values: Vec<_> = values.into_iter().map(Some).collect();
        rows.into_iter().map(move |row| {
            let at = row.at as usize;
            let key = String::from_utf8(pool[at..at + row.size as usize].to_vec()).unwrap();
            (key, values[row.slot as usize].take().unwrap())
        })
    }
}
