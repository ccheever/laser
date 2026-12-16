// Units::owner_by_directory on the published owner map
// (shared/unit_owner.lsrk). The host projects each local package's
// directory and name once, in name order, as span words over one text. K
// builds the table and answers every owner query; the host keeps the words
// K wrote and reads the owner's name from K's span.
pub(crate) struct LoOwnerMap {
    pairs: Vec<u64>,
    text: Vec<u8>,
    slots: Vec<u32>,
}

// An empty map still holds the one-slot table K builds for no packages, so
// every lookup reaches K.
impl Default for LoOwnerMap {
    fn default() -> Self {
        let mut map = Self { pairs: Vec::new(), text: Vec::new(), slots: Vec::new() };
        map.build();
        map
    }
}

impl LoOwnerMap {
    #[cfg_attr(not(test), allow(dead_code))]
    fn from_packages(packages: &BTreeMap<String, Package>) -> Self {
        let mut map = Self::default();
        for (name, package) in packages {
            map.push(&package.directory, name);
        }
        map.build();
        map
    }

    fn push(&mut self, directory: &str, name: &str) {
        for s in [directory, name] {
            self.pairs.push((self.text.len() as u64) << 32 | s.len() as u64);
            self.text.extend_from_slice(s.as_bytes());
        }
    }

    // HashMap::insert for fixtures: a later package with the same directory
    // owns it, as a later insert does.
    #[cfg(test)]
    pub(crate) fn insert(&mut self, directory: String, name: String) {
        self.push(&directory, &name);
        self.build();
    }

    fn build(&mut self) {
        assert!(self.text.len() <= u32::MAX as usize, "an owner map text past 4 GiB");
        loop {
            let need = lo_port::ffi::lo_units_owner_map(&self.pairs, &self.text, &mut self.slots).unwrap();
            assert_eq!(need >> 63, 0, "the owner map was refused at word {}", need & 0xffff_ffff);
            if need as usize <= self.slots.len() {
                break;
            }
            self.slots.resize(need as usize, 0);
        }
        #[cfg(test)]
        if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("dirs") {
            self.slots.fill(0);
        }
    }

    // The owning package position, and the directories tested.
    fn find(&self, path: &str) -> (Option<usize>, u64) {
        let answer =
            lo_port::ffi::lo_units_owner_of(path.as_bytes(), &self.pairs, &self.text, &self.slots).unwrap();
        assert_ne!(answer, u64::MAX, "the owner table does not belong to its map");
        ((answer as u32).checked_sub(1).map(|i| i as usize), answer >> 32)
    }

    fn name(&self, position: usize) -> &str {
        let w = self.pairs[2 * position + 1];
        std::str::from_utf8(&self.text[(w >> 32) as usize..][..(w & 0xffff_ffff) as usize]).unwrap()
    }
}

// The owner query on either form of the map: the K table Units keeps
// under the adapter, or the stock HashMap that the generated comparison
// projects in sorted order first.
trait LoOwners {
    fn lo_find(&self, path: &str) -> (Option<&str>, u64);
}

impl LoOwners for LoOwnerMap {
    fn lo_find(&self, path: &str) -> (Option<&str>, u64) {
        let (position, checks) = self.find(path);
        (position.map(|p| self.name(p)), checks)
    }
}

impl LoOwners for HashMap<String, String> {
    fn lo_find(&self, path: &str) -> (Option<&str>, u64) {
        let mut rows: Vec<_> = self.iter().collect();
        rows.sort_unstable();
        let mut map = LoOwnerMap::default();
        for (directory, name) in &rows {
            map.push(directory, name);
        }
        map.build();
        let (position, checks) = map.find(path);
        (position.map(|p| rows[p].1.as_str()), checks)
    }
}
