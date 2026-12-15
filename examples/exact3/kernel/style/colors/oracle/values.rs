impl Values {
    pub fn of(colors: impl IntoIterator<Item = ColorValue>) -> Values {
        let mut keys = Vec::new();
        let mut out = Vec::new();
        for c in colors {
            if let ColorValue::Wide(id) = c {
                if k::ks_values_find(&keys, id.into()).unwrap() as usize == keys.len() {
                    if let Some(w) = wide(id) {
                        keys.push(id.into());
                        out.push((id, w));
                    }
                }
            }
        }
        Values(out.into())
    }
    pub fn get(&self, id: u16) -> Option<Arc<WideValue>> {
        let keys = self.0.iter().map(|v| u32::from(v.0)).collect::<Vec<_>>();
        self.0
            .get(k::ks_values_find(&keys, id.into()).unwrap() as usize)
            .map(|x| x.1.clone())
    }
}
