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
        compact::encode(self.uncompressed_bytes(), true)
    }
    pub fn open<G: Game>(&self) -> Result<Sim, LoadError> {
        self.drive::<G>(None::<fn(&[(u64, Vec<u8>)]) -> Content>)
    }
    pub fn open_with_content<G: Game>(
        &self,
        make: impl FnOnce(&[(u64, Vec<u8>)]) -> Content,
    ) -> Result<Sim, LoadError> {
        self.drive::<G>(Some(make))
    }
    fn drive<G: Game>(
        &self,
        mut make: Option<impl FnOnce(&[(u64, Vec<u8>)]) -> Content>,
    ) -> Result<Sim, LoadError> {
        let mut op = gc::gc_archives_opening(&self.desc, make.is_some()).unwrap();
        let mut content = None::<Content>;
        let mut result = None;
        while op.request != 0 {
            match op.request {
                4 => result = Some(Sim::load::<G>(self.uncompressed_bytes())),
                5 => content = Some(Content::default()),
                6 => {
                    content
                        .as_ref()
                        .unwrap()
                        .add(self.supplied[op.index as usize].1.clone());
                }
                7 => {
                    let span = gc::gc_frozen_snapshot_open_with_content(&self.desc).unwrap();
                    content = Some(make.take().unwrap()(
                        &self.supplied[span.first as usize..(span.first + span.count) as usize],
                    ));
                }
                8 => {
                    result = Some(Sim::load_with::<G>(
                        self.uncompressed_bytes(),
                        content.as_ref().unwrap(),
                    ))
                }
                _ => unreachable!(),
            }
            op = gc::gc_archives_opened(op, result.as_ref().is_none_or(Result::is_ok)).unwrap();
        }
        let result = result.unwrap();
        assert_eq!(op.error != 0, result.is_err());
        result
    }
}
impl Sim {
    #[track_caller]
    pub fn freeze(&self) -> FrozenSnapshot {
        self.freeze_pins(None)
    }
    #[track_caller]
    pub fn freeze_with_content(&self, supplied: Vec<(u64, Vec<u8>)>) -> FrozenSnapshot {
        self.freeze_pins(Some(supplied))
    }
    #[track_caller]
    fn freeze_pins(&self, mut given: Option<Vec<(u64, Vec<u8>)>>) -> FrozenSnapshot {
        let mut op = gc::gc_archives_freezing(
            given.is_some(),
            given.as_ref().map_or(0, Vec::len).try_into().unwrap(),
        )
        .unwrap();
        let mut supplied = Vec::new();
        let explicit = op.request == 2;
        match op.request {
            1 => {
                if let Some(source) = self.content_source() {
                    source.each(|digest, bytes| {
                        let mut pin = vec![0; bytes.len()];
                        op = gc::gc_archives_pin(op, bytes, &mut pin).unwrap();
                        assert_eq!(op.index as usize, supplied.len());
                        supplied.push((digest, pin));
                    });
                }
            }
            2 => supplied = given.take().unwrap(),
            _ => unreachable!(),
        }
        op = gc::gc_archives_pinned(op).unwrap();
        assert_eq!(op.request, 3);
        let bytes = self.save_uncompressed();
        let desc = if explicit {
            gc::gc_sim_freeze_with_content(&bytes, self.tick().0, op.limit)
        } else {
            gc::gc_sim_freeze(&bytes, self.tick().0, op.limit)
        }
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
