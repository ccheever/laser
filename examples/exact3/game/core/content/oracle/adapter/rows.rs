use crate::content_k as k;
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
    pub(crate) fn payload<T: LookRow>(&self, slot: u32) -> Option<T> {
        self.0[slot as usize].2.downcast_ref().cloned()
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
        crate::look_read::read(rows, bake, key, 2, |_| unreachable!())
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
