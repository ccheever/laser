// Keep the original Rust witnesses alive for one K registry. IDs never
// contain an address or a hash of the component name.
use exact_game_store::At;
use std::any::TypeId;

#[derive(Default)]
pub struct Witnesses {
    types: Vec<TypeId>,
    sites: Vec<At>,
}

impl Witnesses {
    pub fn key<T: 'static>(&mut self) -> u64 {
        let type_id = TypeId::of::<T>();
        if let Some(i) = self.types.iter().position(|id| *id == type_id) {
            return i as u64 + 1;
        }
        self.types.push(type_id);
        self.types.len() as u64
    }

    pub fn retain(&mut self, id: u32, site: At) -> bool {
        if id == u32::MAX {
            return false;
        }
        if id as usize == self.sites.len() {
            self.sites.push(site);
            return true;
        }
        self.resolve(id) == Some(site)
    }

    pub fn resolve(&self, id: u32) -> Option<At> {
        self.sites.get(id as usize).copied()
    }
}
