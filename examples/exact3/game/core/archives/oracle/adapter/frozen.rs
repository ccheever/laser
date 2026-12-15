use super::LoadError;
use crate::{gc, Content, Game, Identity, Sim, Tick};
mod compact;
pub use compact::compact_save;

#[derive(Clone, Debug, PartialEq)]
pub struct FrozenSnapshot {
    desc: gc::GcFrozenSnapshot,
    bytes: Vec<u8>,
    supplied: Vec<(u64, Vec<u8>)>,
}
impl Eq for FrozenSnapshot {}
impl FrozenSnapshot {
    pub fn identity(&self) -> Identity {
        let d = gc::gc_frozen_snapshot_identity(&self.desc).unwrap();
        Identity {
            logic: d.logic,
            content: d.content,
        }
    }
    pub fn tick(&self) -> Tick {
        Tick(gc::gc_frozen_snapshot_tick(&self.desc).unwrap())
    }
    pub fn uncompressed_bytes(&self) -> &[u8] {
        &self.bytes[..gc::gc_frozen_snapshot_uncompressed_bytes(&self.desc).unwrap() as usize]
    }
    pub fn supplied_content(&self) -> &[(u64, Vec<u8>)] {
        &self.supplied[..gc::gc_frozen_snapshot_supplied_content(&self.desc).unwrap() as usize]
    }
    pub fn to_save_bytes(&self) -> Result<Vec<u8>, LoadError> {
        compact_save(self.uncompressed_bytes())
    }
    pub fn open<G: Game>(&self) -> Result<Sim, LoadError> {
        if gc::gc_frozen_snapshot_open(&self.desc).unwrap() {
            self.open_with_content::<G>(|bundles| {
                let c = Content::default();
                for (_, b) in bundles {
                    c.add(b.clone());
                }
                c
            })
        } else {
            Sim::load::<G>(self.uncompressed_bytes())
        }
    }
    pub fn open_with_content<G: Game>(
        &self,
        make: impl FnOnce(&[(u64, Vec<u8>)]) -> Content,
    ) -> Result<Sim, LoadError> {
        let span = gc::gc_frozen_snapshot_open_with_content(&self.desc).unwrap();
        let c = make(&self.supplied[span.first as usize..(span.first + span.count) as usize]);
        Sim::load_with::<G>(self.uncompressed_bytes(), &c)
    }
}
impl Sim {
    #[track_caller]
    pub fn freeze(&self) -> FrozenSnapshot {
        let mut supplied = Vec::new();
        if let Some(source) = self.content_source() {
            source.each(|d, b| supplied.push((d, b.to_vec())));
        }
        let bytes = self.save_uncompressed();
        let desc =
            gc::gc_sim_freeze(&bytes, self.tick().0, supplied.len().try_into().unwrap()).unwrap();
        FrozenSnapshot {
            desc,
            bytes,
            supplied,
        }
    }
    #[track_caller]
    pub fn freeze_with_content(&self, supplied: Vec<(u64, Vec<u8>)>) -> FrozenSnapshot {
        let bytes = self.save_uncompressed();
        let desc = gc::gc_sim_freeze_with_content(
            &bytes,
            self.tick().0,
            supplied.len().try_into().unwrap(),
        )
        .unwrap();
        FrozenSnapshot {
            desc,
            bytes,
            supplied,
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod worker;
#[cfg(not(target_arch = "wasm32"))]
pub use worker::{BackgroundSaver, SaverStatus};
