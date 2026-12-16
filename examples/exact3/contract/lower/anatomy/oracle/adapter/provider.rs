// The membership call has already selected and ordered these components.
// Package IDs remain canonical for this file. The syntax handles stay
// borrowed and the edge list is shared by all injects and rounds.
struct AnatomyProviders<'a> {
    packages: Vec<u32>,
    edges: Vec<u32>,
    declarations: Vec<u32>,
    operands: Vec<(usize, &'a Expr)>,
    keys: std::collections::HashMap<&'a str, u32>,
}

impl<'a> AnatomyProviders<'a> {
    fn project(components: &[(&'a Component, u32)]) -> Self {
        let mut result = Self {
            packages: components.iter().map(|&(_, id)| id).collect(),
            edges: vec![],
            declarations: vec![],
            operands: vec![],
            keys: std::collections::HashMap::new(),
        };
        // Translate the local view dictionary to declaration ordinals.
        // Include duplicate spellings. K distinguishes uses from other
        // occurrences and applies the package boundary during traversal.
        let mut ordinals = std::collections::HashMap::<&str, Vec<u32>>::new();
        for (i, (c, _)) in components.iter().enumerate() {
            ordinals.entry(&c.name).or_default().push(u32::try_from(i).unwrap());
        }
        for (i, &(c, _)) in components.iter().enumerate() {
            let writer = u32::try_from(i).unwrap();
            let view = super::AnatomyView::new(&c.view);
            for (j, spelling) in view.names.iter().enumerate() {
                let Some(ids) = ordinals.get(spelling.as_str()) else { continue };
                let key = u32::try_from(j).unwrap();
                match cl_ffi::cl_anatomy_uses(&view.data, &view.payload, key).unwrap() {
                    0 => (),
                    1 => {
                        for &id in ids {
                            result.edges.extend([writer, id]);
                        }
                    }
                    _ => panic!("invalid component view"),
                }
            }
            for b in &c.provides {
                let id = u32::try_from(result.keys.len()).unwrap();
                let key = *result.keys.entry(b.name.as_str()).or_insert(id);
                let register = u32::try_from(result.operands.len()).unwrap();
                result.declarations.extend([writer, key, register]);
                result.operands.push((i, &b.expr));
            }
        }
        result
    }

    fn provided(&self, component: usize, name: &str, values: &[u8]) -> bool {
        let index = u32::try_from(component).unwrap();
        let key = self.keys.get(name).copied().unwrap_or(u32::MAX);
        let mut seen = vec![0; self.packages.len()];
        match cl_ffi::cl_anatomy_provided(
            &self.packages, &self.edges, &self.declarations, index, key, values, &mut seen,
        ).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("invalid provider projection"),
        }
    }
}
