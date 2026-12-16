#[derive(Clone, Default)]
pub struct Values {
    index: k::KsValues,
    keys: Vec<u32>,
    handles: Vec<u32>,
    // Foreign Arc roots in capture order, including the key required by Debug.
    roots: Vec<(u16, Arc<WideValue>)>,
}
impl std::fmt::Debug for Values {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Values").field(&self.roots).finish()
    }
}
impl Values {
    pub fn of(colors: impl IntoIterator<Item = ColorValue>) -> Values {
        let mut out = Self::default();
        for c in colors {
            let (tag, bits) = marks::packed(c);
            let Ok(t) = table() else { continue };
            let n = out.index.count as usize + 1;
            out.keys.resize(n, 0);
            out.handles.resize(n, 0);
            let handle = k::ks_capture_add(
                tag,
                bits as u32,
                &t.live,
                &mut out.index,
                &mut out.keys,
                &mut out.handles,
            )
            .unwrap();
            match handle {
                0 => {}
                u32::MAX => {
                    drop(t);
                    stale(bits as u16)
                }
                h => out.roots.push((
                    bits as u16,
                    t.handles[h as usize - 1].as_ref().unwrap().clone(),
                )),
            }
        }
        out
    }
    pub fn get(&self, id: u16) -> Option<Arc<WideValue>> {
        let h = k::ks_capture_get(id.into(), self.index, &self.keys, &self.handles).unwrap();
        Some(self.roots[h.checked_sub(1)? as usize].1.clone())
    }
}
