// The checker still lends Rust names and types to frame::Frame. K has
// already chosen each row, index and type ID, including synthetic rows.
use crate::{calls, pages, ComponentTypes, Ref, Scope, Types};
use contract_syntax::Component;
use std::sync::Arc;
mod bridge;
mod scopes;
mod views;

impl Types {
    /// Return the declaration frame for a checked component.
    pub fn component_scope(&self, c: &Component, ct: &ComponentTypes) -> Scope {
        #[cfg(test)]
        crate::component::SCOPE_BUILDS.with(|count| count.set(count.get() + 1));
        let mut values = bridge::Publication::open(0, 0, 0, 0);
        values.mirror = Some(Vec::new());
        let mut directory = scopes::Directory::open(0);
        let frame = directory.declarations(&mut values, c, ct, &self.shapes);
        let types = values.mirror.unwrap();
        let at = 3 + frame as usize * 4;
        let start = directory.scopes[at + 2] as usize * 4;
        let size = directory.scopes[at + 3] as usize * 4;
        let names = directory.rows[start..][..size]
            .chunks_exact(4)
            .map(|r| {
                let reference = match r[1] {
                    0 => Ref::Slot(r[2]),
                    1 => Ref::Derive(r[2]),
                    2 => Ref::Resource(r[2]),
                    3 => Ref::Mutation(r[2]),
                    4 => Ref::Action(r[2]),
                    5 => Ref::Prop(r[2]),
                    _ => unreachable!(),
                };
                (
                    values.strings[r[0] as usize].clone(),
                    reference,
                    types[r[3] as usize].clone(),
                )
            })
            .collect();
        let mut scope = Scope {
            component: Arc::from(c.name.as_str()),
            action_captures: calls::captures(c),
            paginated: pages::indices(c),
            ..Scope::default()
        };
        scope.push(names);
        scope
    }
}
