use crate::{
    authoring::{Authored, LookRow},
    content_k as k, data, GlobalOut, Out, ViewTick,
};
#[derive(Clone, Copy)]
pub struct LookBake {
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    pub(crate) description: u64,
    pub(crate) rows: &'static [(u64, u64, &'static [u8])],
}
impl LookBake {
    // const construction is a literal projection, including in generated listings.
    pub const fn new(description: u64, rows: &'static [(u64, u64, &'static [u8])]) -> Self {
        let _ = description;
        Self {
            #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
            description,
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
            let b = bake.unwrap();
            let expected = crate::authoring::describe::<G, A>()
                .unwrap_or_else(|e| panic!("{e}"))
                .digest();
            if k::gc_authoring_look_bake(b.description(), expected, bake.is_some(), delivery)
                .unwrap()
                != 0
            {
                return Err(crate::present::scopes::description(b.description, expected));
            }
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
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))] record: impl FnOnce(
        crate::read::Dependency,
    ),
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
    let read = k::gc_content_scope(
        directory,
        T::NAME.as_bytes(),
        key.as_bytes(),
        &keys,
        mode,
        delivery,
    )
    .unwrap();
    let data = baked.get(read.index as usize).map_or(&[][..], |r| r.2);
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    if read.dependency != 0 {
        record(crate::read::Dependency::Look(read.row, read.key));
    }
    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
    if provider == 3 {
        rows.unwrap().probes(read.probes);
    }
    let value = match k::gc_content_read_request(provider, &read, data).unwrap() {
        1 => data::decode(&data[read.first as usize..][..read.count as usize]).ok(),
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        2 => rows.unwrap().payload(read.slot),
        _ => None,
    };
    if k::gc_content_read_complete(read.code, value.is_some()).unwrap() != 0 {
        crate::present::scopes::missing(T::NAME, key.into());
    }
    value.unwrap()
}
impl GlobalOut<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 0);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(self.look_rows, self.bake, key, 0, |d| {
            self.recorder.record(d)
        })
    }
}
impl Out<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 1);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(self.global.look_rows, self.global.bake, key, 1, |d| {
            self.global.recorder.record(d)
        })
    }
}
impl ViewTick<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        return read(None, key, 2);
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        read(self.look_rows, self.bake, key, 2, |_| unreachable!())
    }
}
