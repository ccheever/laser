use super::bridge::{reference, Publication, FAILED, NONE};
use contract_syntax::{Component, EXACT_RM_RESOURCE, EXACT_RM_SHAPE};
use contract_types::{Checked, ComponentTypes, Ref, Scope, Shapes, Ty};
use ct_ffi::ffi as k;

#[derive(Default)]
pub struct Directory {
    pub names: Vec<u32>,
    pub scopes: Vec<u32>,
    pub rows: Vec<u32>,
}

impl Directory {
    pub fn open(generation: u32) -> Self {
        let mut store = Self {
            names: vec![0; 2],
            scopes: vec![0; 7],
            rows: vec![],
        };
        assert_eq!(
            k::ct_component_begin(&mut store.names, &mut store.scopes, generation),
            Ok(1)
        );
        store
    }
    pub fn component(
        &mut self,
        p: &mut Publication,
        checked: &Checked<'_>,
        index: usize,
        c: &Component,
    ) -> u32 {
        self.declarations(
            p,
            c,
            &checked.types.components[index],
            &checked.types.shapes,
        )
    }
    pub fn declarations(
        &mut self,
        p: &mut Publication,
        c: &Component,
        ct: &ComponentTypes,
        h: &Shapes,
    ) -> u32 {
        let counts = [
            ct.props.len(),
            ct.slots.len(),
            ct.derives.len(),
            ct.resources.len(),
            ct.mutations.len(),
            ct.actions.len(),
        ]
        .map(|i| u32::try_from(i).unwrap());
        let mut pairs = Vec::new();
        let mut pair = |s: &str, t: &Ty| pairs.extend([p.name(s), p.ty(t)]);
        for (a, t) in c.props.iter().chain(&c.injects).zip(&ct.props) {
            pair(&a.name, t);
        }
        for (a, t) in c.states.iter().zip(&ct.slots) {
            pair(&a.name, t);
        }
        for (a, t) in c.derives.iter().zip(&ct.derives) {
            pair(&a.name, t);
        }
        for (a, t) in c.resources.iter().zip(&ct.resources) {
            pair(&a.name, t);
        }
        for (a, t) in c.mutations.iter().zip(&ct.mutations) {
            pair(&a.name, &Ty::Option(Box::new(t.clone())));
        }
        if h.map.contains_key(EXACT_RM_SHAPE) {
            pairs.extend([
                p.name(EXACT_RM_RESOURCE),
                p.ty(&Ty::Record(EXACT_RM_SHAPE.into())),
            ]);
        } else {
            pairs.extend([NONE, NONE])
        }
        if let Some(slot) = h
            .route_slot
            .as_ref()
            .filter(|_| h.route_components.contains(&c.name))
        {
            pairs.extend([p.name(slot), p.ty(&Ty::Record("Router".into()))]);
        } else {
            pairs.extend([NONE, NONE])
        }
        for (a, args) in c.actions.iter().zip(&ct.actions) {
            pairs.extend([p.name(&a.name), p.ty(&Ty::Action(Some(args.clone())))]);
        }
        let key = p.name(&c.name);
        self.names.resize(self.names.len() + 2, 0);
        self.scopes.resize(self.scopes.len() + 4, 0);
        self.rows
            .resize(self.scopes[2] as usize * 4 + pairs.len() * 2, 0);
        let id = k::ct_component_scope(
            &mut self.names,
            &mut self.scopes,
            &mut self.rows,
            &p.types,
            p.header[0],
            key,
            &counts,
            &pairs,
        )
        .unwrap();
        assert!(id > 0 && id < FAILED - 1);
        assert_eq!(k::ct_component_find(&self.names, p.header[0], key), Ok(id));
        id
    }
    pub fn child(
        &mut self,
        p: &mut Publication,
        parent: u32,
        kind: u32,
        names: &[(String, Ref, Ty)],
    ) -> u32 {
        let mut rows = vec![];
        for (name, reference_kind, ty) in names {
            let (k, i) = reference(*reference_kind);
            rows.extend([p.name(name), k, i, p.ty(ty)]);
        }
        self.scopes.resize(self.scopes.len() + 4, 0);
        self.rows
            .resize(self.scopes[2] as usize * 4 + rows.len(), 0);
        let id = k::ct_component_child(
            &mut self.scopes,
            &mut self.rows,
            &p.types,
            p.header[0],
            parent,
            kind,
            &rows,
        )
        .unwrap();
        assert!(id > parent && id < FAILED - 1);
        id
    }
    pub fn infer(&self, p: &Publication, occurrence: u32, scope: u32, name: u32) -> u32 {
        k::ct_infer_occurrence(
            &p.header,
            &p.entries,
            &self.scopes,
            &self.rows,
            &p.types,
            p.header[0],
            occurrence,
            scope,
            name,
        )
        .unwrap()
    }
}

// A checker callback takes a borrowed expression and the matching Rust
// scope while the driver is mixed. Its K child must be created in the
// same operation as the Rust child, before either is used.
pub fn call(
    p: &mut Publication,
    d: &mut Directory,
    parent: u32,
    scope: &Scope,
    names: Vec<(String, Ref, Ty)>,
) -> (u32, Scope) {
    let child = d.child(p, parent, 2, &names);
    let mut active = scope.clone();
    active.push(names);
    (child, active)
}
