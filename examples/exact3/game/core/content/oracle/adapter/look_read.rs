use crate::{
    authoring::{Authored, LookRow},
    content_k as k, data, GlobalOut, Out, ViewTick,
};
#[derive(Clone, Copy)]
pub struct LookBake {
    pub(crate) description: u64,
    pub(crate) rows: &'static [(u64, u64, &'static [u8])],
}
impl LookBake {
    // const construction is a literal projection, including in generated listings.
    pub const fn new(description: u64, rows: &'static [(u64, u64, &'static [u8])]) -> Self {
        Self { description, rows }
    }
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
    if let Some(b) = bake {
        let expected = crate::authoring::describe::<G, A>()
            .unwrap_or_else(|e| panic!("{e}"))
            .digest();
        if k::gc_authoring_look_bake(b.description(), expected, true, false).unwrap() != 0 {
            return Err(crate::present::scopes::description(b.description, expected));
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
    rows: Option<&crate::LookRows>,
    bake: Option<LookBake>,
    key: &str,
    mode: u32,
    record: impl FnOnce(crate::read::Dependency),
) -> T {
    let args = data::encode(&T::KEYS.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let baked;
    let directory = if let Some(rows) = rows {
        rows.directory()
    } else {
        baked = directory(bake);
        &baked.0
    };
    let (name, spelling, keys) = (T::NAME.as_bytes(), key.as_bytes(), &args[4..]);
    let read = match mode {
        0 => k::gc_global_out_look_row(directory, name, spelling, keys, false),
        1 => k::gc_out_look_row(directory, name, spelling, keys, false),
        _ => k::gc_view_tick_look_row(directory, name, spelling, keys),
    }
    .unwrap();
    if read.dependency != 0 {
        record(crate::read::Dependency::Look(read.row, read.key));
    }
    let missing = || -> T { crate::present::scopes::missing(T::NAME, key.into()) };
    if let Some(rows) = rows {
        rows.probes(read.probes);
    }
    if read.code != 0 {
        missing();
    }
    if let Some(rows) = rows {
        return rows.payload(read.slot).unwrap_or_else(missing);
    }
    data::decode(bake.unwrap().rows[read.index as usize].2).unwrap_or_else(|_| missing())
}
impl GlobalOut<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        read(self.look_rows, self.bake, key, 0, |d| {
            self.recorder.record(d)
        })
    }
}
impl Out<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        read(self.global.look_rows, self.global.bake, key, 1, |d| {
            self.global.recorder.record(d)
        })
    }
}
impl ViewTick<'_> {
    pub fn look_row<T: LookRow>(&self, key: &str) -> T {
        read(self.look_rows, self.bake, key, 2, |_| unreachable!())
    }
}
