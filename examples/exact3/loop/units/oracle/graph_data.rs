struct LoGraph<'a> {
    names: Vec<&'a str>,
    offsets: Vec<u32>,
    edges: Vec<u32>,
}

impl<'a> LoGraph<'a> {
    fn new(units: &'a Units) -> Self {
        // Intern the catalog including any unresolved dependency names.
        let names: Vec<_> = units
            .packages
            .keys()
            .chain(units.packages.values().flat_map(|p| &p.dependencies))
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut offsets = vec![0];
        let mut edges = Vec::new();
        for name in &names {
            if let Some(p) = units.packages.get(*name) {
                for dep in &p.dependencies {
                    edges.push(
                        names
                            .binary_search(&dep.as_str())
                            .unwrap()
                            .try_into()
                            .unwrap(),
                    );
                }
            }
            offsets.push(edges.len().try_into().unwrap());
        }
        Self {
            names,
            offsets,
            edges,
        }
    }
    fn slot(&self, name: &str) -> u32 {
        self.names
            .binary_search(&name)
            .map_or(u32::MAX, |v| v.try_into().unwrap())
    }
}
