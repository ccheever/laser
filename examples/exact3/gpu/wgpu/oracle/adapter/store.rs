use crate::{SurfaceId, k};
use std::ops::Index;
pub(crate) trait Key {
    type Bytes: AsRef<[u8]>;
    fn bytes(&self) -> Self::Bytes;
}
impl Key for u32 {
    type Bytes = [u8; 4];
    fn bytes(&self) -> Self::Bytes {
        self.to_be_bytes()
    }
}
impl Key for SurfaceId {
    type Bytes = [u8; 4];
    fn bytes(&self) -> Self::Bytes {
        self.0.to_be_bytes()
    }
}
#[cfg(not(target_arch = "wasm32"))]
impl Key for crate::ShaderKey {
    type Bytes = [u8; 32];
    fn bytes(&self) -> Self::Bytes {
        self.0
    }
}

// K controls the directory. Only the typed objects may be moved by Rust.
pub(crate) struct Store<I, T> {
    keys: Vec<u8>,
    objects: Vec<(I, T)>,
}
impl<I, T> Default for Store<I, T> {
    fn default() -> Self {
        Self {
            keys: vec![],
            objects: vec![],
        }
    }
}
impl<I: Key, T> Store<I, T> {
    pub fn new() -> Self {
        Self::default()
    }
    fn slot(&self, key: &I) -> Option<usize> {
        let x = k::wg_find(&self.keys, key.bytes().as_ref(), self.objects.len() as u32).unwrap();
        (x as u32 == 1).then_some((x >> 32) as usize)
    }
    pub fn insert(&mut self, key: I, value: T) -> Option<T> {
        let bytes = key.bytes();
        loop {
            let action = k::wg_change(
                &mut self.keys,
                bytes.as_ref(),
                self.objects.len() as u32,
                false,
            )
            .unwrap();
            let i = (action >> 32) as usize;
            match action as u32 {
                1 => return Some(std::mem::replace(&mut self.objects[i].1, value)),
                2 => {
                    self.objects.insert(i, (key, value));
                    return None;
                }
                4 => self.keys.resize(self.keys.len() + bytes.as_ref().len(), 0),
                _ => unreachable!(),
            }
        }
    }
    pub fn remove(&mut self, key: &I) -> Option<T> {
        let x = k::wg_change(
            &mut self.keys,
            key.bytes().as_ref(),
            self.objects.len() as u32,
            true,
        )
        .unwrap();
        match x as u32 {
            0 => None,
            3 => Some(self.objects.remove((x >> 32) as usize).1),
            _ => unreachable!(),
        }
    }
    pub fn get(&self, key: &I) -> Option<&T> {
        self.slot(key).map(|i| &self.objects[i].1)
    }
    pub fn get_mut(&mut self, key: &I) -> Option<&mut T> {
        self.slot(key).map(|i| &mut self.objects[i].1)
    }
    pub fn contains_key(&self, key: &I) -> bool {
        self.slot(key).is_some()
    }
    pub fn keys(&self) -> impl Iterator<Item = &I> {
        self.objects.iter().map(|p| &p.0)
    }
    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.objects.iter().map(|p| &p.1)
    }
    pub fn iter(&self) -> impl Iterator<Item = &(I, T)> {
        self.objects.iter()
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&I, &mut T)> {
        self.objects.iter_mut().map(|(k, v)| (&*k, v))
    }
    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.objects.is_empty()
    }
}
impl<I: Key, T> Index<&I> for Store<I, T> {
    type Output = T;
    fn index(&self, key: &I) -> &T {
        self.get(key).expect("validated key")
    }
}
