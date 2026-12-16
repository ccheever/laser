use crate::{
    authoring::{Authored, LookRow},
    content_k as k, data, GlobalOut, Out, ViewTick,
};
#[derive(Clone, Copy)]
pub struct LookBake {
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub(crate) description: u64,
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    scope: Option<k::GcScopeBake>,
    pub(crate) rows: &'static [(u64, u64, &'static [u8])],
}
impl LookBake {
    // const construction is a literal projection, including in generated listings.
    pub const fn new(description: u64, rows: &'static [(u64, u64, &'static [u8])]) -> Self {
        let _ = description;
        Self {
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            description,
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            scope: None,
            rows,
        }
    }
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub fn description(self) -> u64 {
        let b =
            k::gc_authoring_look_bake_new(self.description, self.rows.len().try_into().unwrap())
                .unwrap();
        k::gc_authoring_look_bake_description(b).unwrap()
    }
}
pub fn look_bake<G: crate::Game, A: Authored>() -> Result<Option<LookBake>, data::refusal::Fragment>
{
    let bake = A::bake();
    let delivery = cfg!(all(target_arch = "wasm32", not(debug_assertions)));
    if k::gc_content_describe_request(bake.is_some(), delivery).unwrap() {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        unreachable!("delivery requested a development description");
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        {
            let mut b = bake.unwrap();
            let expected = crate::authoring::describe::<G, A>()
                .unwrap_or_else(|e| panic!("{e}"))
                .digest();
            let (rows, bytes) = directory(bake);
            let scope = k::gc_content_validate_bake(b.description(), expected, true, &rows, &bytes)
                .unwrap();
            if scope.code != 0 {
                return Err(crate::look_rows::no::description(b.description, expected));
            }
            b.scope = Some(scope);
            return Ok(Some(b));
        }
    }
    Ok(bake)
}
pub(crate) fn directory(bake: Option<LookBake>) -> (Vec<u64>, Vec<u8>) {
    let mut words = vec![];
    let mut bytes = vec![];
    for &(row, key, payload) in bake.map_or(&[][..], |b| b.rows) {
        words.extend([row, key, bytes.len() as u64, 0, payload.len() as u64, 0]);
        bytes.extend(payload);
    }
    (words, bytes)
}
pub(crate) fn read<T: LookRow>(
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))] rows: Option<&crate::LookRows>,
    bake: Option<LookBake>,
    key: &str,
    mode: u32,
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))] recorder: Option<
        &crate::read::Recorder<'_>,
    >,
) -> T {
    let mut keys = Vec::new();
    for key in T::KEYS {
        keys.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
        keys.extend(key.as_bytes());
    }
    let delivery = cfg!(all(target_arch = "wasm32", not(debug_assertions)));
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    let overrides = rows.is_some();
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    let overrides = false;
    let provider =
        k::gc_content_provider(delivery, overrides, bake.is_some(), T::BAKE.is_some()).unwrap();
    let baked = match provider {
        1 => bake,
        2 => T::BAKE,
        _ => None,
    }
    .map_or(&[][..], |b| b.rows);
    let mut metadata = Vec::with_capacity(baked.len() * 6);
    for &(id, key, bytes) in baked {
        metadata.extend([id, key, 0, 0, bytes.len() as u64, 0]);
    }
    let directory = metadata.as_slice();
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    let directory = if provider == 3 {
        rows.unwrap().directory()
    } else {
        directory
    };
    let read_scope = || {
        k::gc_content_scope(
            directory,
            T::NAME.as_bytes(),
            key.as_bytes(),
            &keys,
            mode,
            delivery,
        )
        .unwrap()
    };
    #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
    let read = read_scope();
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    let read = match (provider, bake.and_then(|b| b.scope)) {
        (1, Some(scope)) => k::gc_content_baked_scope(
            &scope,
            directory,
            T::NAME.as_bytes(),
            key.as_bytes(),
            &keys,
            mode == 2,
        )
        .unwrap(),
        _ => read_scope(),
    };
    let data = baked.get(read.index as usize).map_or(&[][..], |r| r.2);
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    if let Some(recorder) = recorder {
        observe(recorder, &read);
    }
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    if provider == 3 {
        rows.unwrap().probes(read.probes);
    }
    let value = match k::gc_content_read_request(provider, &read, data).unwrap() {
        1 => data::decode(&data[read.first as usize..][..read.count as usize]).ok(),
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        2 => rows.unwrap().payload(&read),
        _ => None,
    };
    if k::gc_content_read_complete(read.code, value.is_some()).unwrap() != 0 {
        #[cfg(not(target_arch = "wasm32"))]
        std::panic::panic_any(crate::look_rows::no::missing(T::NAME, key));
        #[cfg(target_arch = "wasm32")]
        crate::present::scopes::missing(T::NAME, key.into());
    }
    value.unwrap()
}
impl GlobalOut<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 0);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(self.look_rows, self.bake, key, 0, Some(self.recorder))
    }
}
impl Out<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 1);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(
            self.global.look_rows,
            self.global.bake,
            key,
            1,
            Some(self.global.recorder),
        )
    }
}
impl ViewTick<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 2);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(self.look_rows, self.bake, key, 2, None)
    }
}

#[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
fn observe(recorder: &crate::read::Recorder<'_>, read: &k::GcContentRead) {
    use crate::read::Dependency;
    let active = recorder.active.get();
    #[cfg(debug_assertions)]
    let faults = recorder.faults;
    #[cfg(not(debug_assertions))]
    let faults = 0;
    let source = if active {
        &recorder.reads
    } else {
        &recorder.outside
    };
    let mut entries = Vec::new();
    for dep in &source.borrow().other {
        if let Dependency::Look(row, key) = *dep {
            entries.extend([3, row, key]);
        }
    }
    let at = entries.len();
    entries.extend([0; 3]);
    let target = k::gc_content_record_look(
        read.dependency != 0,
        active,
        faults,
        read.row,
        read.key,
        &mut entries,
    )
    .unwrap();
    let bank = match target {
        0 => return,
        1 => &recorder.reads,
        2 => &recorder.outside,
        _ => unreachable!("invalid dependency projection"),
    };
    assert_eq!(entries[at], 3);
    bank.borrow_mut()
        .other
        .push(Dependency::Look(entries[at + 1], entries[at + 2]));
}
