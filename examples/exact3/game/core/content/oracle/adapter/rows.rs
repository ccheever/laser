use crate::content_k as k;
// Shared by all the slots of one explicitly bound declaration.
// This holds the conversion function only. All values live in K's byte pool.
struct StyleBinding<T>(fn(u32) -> T);
#[derive(Clone, Default)]
pub struct LookRows(
    Vec<((), (), Rc<dyn Any>)>,
    std::cell::Cell<(u64, u64)>,
    Vec<u64>,
    Vec<u8>,
);
impl LookRows {
    pub(crate) fn directory(&self) -> &[u64] {
        &self.2
    }
    pub fn styles<T: LookRow>(
        entries: impl Iterator<Item = (&'static str, u32)>,
        bind: fn(u32) -> T,
    ) -> Option<Self> {
        let (mut sizes, mut keys, mut values) = (Vec::new(), Vec::new(), Vec::new());
        for (key, value) in entries {
            sizes.push(u32::try_from(key.len()).ok()?);
            keys.extend_from_slice(key.as_bytes());
            values.push(value);
        }
        let mut rows = Self::default();
        rows.2.resize(values.len() * 6, 0);
        rows.3.resize(values.len() * 4 + keys.len(), 0);
        let extent = k::gc_content_style_rows(
            k::gd_fnv1a(T::NAME.as_bytes()).unwrap(),
            &sizes,
            &keys,
            &values,
            &mut rows.2,
            &mut rows.3,
        )
        .unwrap();
        if extent == u64::MAX {
            return None;
        }
        let count = (extent >> 32) as usize;
        rows.2.truncate(count * 6);
        rows.3.truncate(extent as u32 as usize);
        let binding: Rc<dyn Any> = Rc::new(StyleBinding(bind));
        rows.0.resize(count, ((), (), binding));
        Some(rows)
    }
    pub(crate) fn payload<T: LookRow>(&self, read: &k::GcContentRead) -> Option<T> {
        let slot = &self.0[read.slot as usize].2;
        if let Some(binding) = slot.downcast_ref::<StyleBinding<T>>() {
            let bytes = &self.3[read.first as usize..][..read.count as usize];
            let word = k::gc_content_decode_style(read.row, read.key, true, bytes)
                .unwrap()
                .checked_sub(1)?;
            return Some((binding.0)(u32::try_from(word).ok()?));
        }
        slot.downcast_ref().cloned()
    }
    pub(crate) fn probes(&self, count: u32) {
        self.charge(count, false);
    }
    fn charge(&self, probes: u32, decode: bool) {
        let (comparisons, decodes) = self.1.get();
        let work = k::gc_look_rows_work(comparisons, decodes, probes, decode).unwrap();
        self.1.set((work.comparisons, work.decodes));
    }
    fn decode<T: Data>(&self, bytes: &[u8]) -> Result<T, DecodeError> {
        self.charge(0, true);
        data::decode(bytes)
    }
    #[cfg(debug_assertions)]
    pub fn work(&self) -> (u64, u64) {
        self.1.get()
    }
    pub fn set<T: LookRow>(&mut self, key: &str, value: T) {
        self.install(
            k::gd_fnv1a(T::NAME.as_bytes()).unwrap(),
            key,
            &data::encode(&value),
            Rc::new(value),
        );
    }
    fn install(&mut self, row: u64, key: &str, bytes: &[u8], value: Rc<dyn Any>) {
        let used = self.3.len();
        let count = self.0.len();
        self.2.resize(6 * (count + 1), 0);
        self.3.resize(used + key.len() + bytes.len(), 0);
        let id = k::gd_fnv1a(key.as_bytes()).unwrap();
        let result = k::gc_content_install(
            &mut self.2,
            &mut self.3,
            count.try_into().unwrap(),
            used.try_into().unwrap(),
            row,
            id,
            key.as_bytes(),
            bytes,
            false,
        )
        .unwrap();
        self.2.truncate(result.count as usize * 6);
        self.3.truncate(result.used as usize);
        if result.code != 0 {
            crate::content::raise(no::look_part(row, id));
        }
        if result.slot as usize == count {
            self.0.push(((), (), value));
        } else {
            self.0[result.slot as usize].2 = value;
        }
    }
    #[cfg(test)]
    pub(crate) fn get<T: LookRow>(
        rows: Option<&Self>,
        bake: Option<crate::authoring::LookBake>,
        key: &str,
    ) -> T {
        crate::look_read::read(rows, bake, key, 2, None)
    }
}
impl Sim {
    pub fn lend_look_rows(&mut self, rows: Rc<LookRows>) {
        let bake;
        let (old, bytes) = if let Some(previous) = &self.scopes.look_rows {
            (&previous.2, &previous.3)
        } else {
            bake = crate::look_read::directory(self.scopes.bake);
            (&bake.0, &bake.1)
        };
        let mut changes = vec![0; (rows.2.len() + old.len()) / 3];
        let n = k::gc_sim_lend_look_rows(&rows.2, &rows.3, old, bytes, &mut changes).unwrap();
        self.scopes.look_changed.extend(
            changes[..n as usize * 2]
                .chunks_exact(2)
                .map(|p| (p[0], p[1])),
        );
        self.scopes.look_rows = Some(rows);
    }
}
