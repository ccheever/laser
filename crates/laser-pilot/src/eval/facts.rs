//! Dense copies of checked facts on the evaluator's hot paths; sema stays the source of truth.
//! @ref LLP 0007#pilot-call-representation--2026-10-23 — P50 indexes parse-local NodeIds without re-hashing
use super::layout::{Layouts, Slot};
use laser_core::NodeId;
use laser_sema::{
    DefId, Res, Tables, Ty, is_copyable,
    tables::{MethodRes, ViewLoan},
};

#[derive(Clone, Default)]
pub(super) struct Node {
    pub ty: Option<Ty>,
    pub resolved: Option<DefId>,
    pub slot: Option<Slot>,
    pub copyable: Option<bool>,
    pub method: Option<MethodRes>,
    pub moving: bool,
    pub view_return: Option<DefId>,
    pub view_loan: Option<ViewLoan>,
    pub temporary_view: bool,
    pub read_path: bool,
    pub generic_call: bool,
    pub schema_call: bool,
    pub expired_views: Vec<DefId>,
}
pub(super) struct Facts {
    nodes: Vec<Node>,
    missing: Node,
}
impl Facts {
    pub fn new(t: &Tables, layouts: &Layouts) -> Self {
        let max = t
            .types
            .keys()
            .chain(t.resolutions.keys())
            .chain(t.methods.keys())
            .chain(t.callables.keys())
            .chain(t.view_returns.keys())
            .chain(t.view_loans.keys())
            .chain(t.moves.iter())
            .chain(t.read_paths.iter())
            .chain(t.view_temporary_last_uses.keys())
            .chain(t.view_binding_last_uses.values())
            .filter(|n| **n != NodeId::DUMMY)
            .map(|n| n.0 as usize)
            .max();
        let mut nodes = vec![Node::default(); max.map_or(0, |n| n + 1)];
        for (i, node) in nodes.iter_mut().enumerate() {
            let id = NodeId(i as u32);
            node.ty = t.ty(id).cloned();
            node.copyable = node.ty.as_ref().map(|ty| is_copyable(t, ty));
            node.resolved = match t.res(id) {
                Some(Res::Def(d) | Res::SelfValue(d)) => Some(d),
                _ => None,
            };
            node.slot = node
                .resolved
                .and_then(|d| layouts.bindings.get(d.0 as usize).copied().flatten());
            node.method = t.methods.get(&id).cloned();
            node.moving = t.moves.contains(&id);
            node.view_return = t.view_returns.get(&id).copied();
            node.view_loan = t.view_loans.get(&id).cloned();
            node.temporary_view = t.view_temporary_last_uses.contains_key(&id);
            node.read_path = t.read_paths.contains(&id);
            let method_def = node.method.as_ref().map(|m| m.fn_def);
            let callable_def = t
                .callables
                .get(&id)
                .and_then(|cs| cs.first())
                .map(|c| c.sig.def);
            let def = method_def.or(callable_def).or(node.resolved);
            node.generic_call = def.and_then(|d| t.fn_sigs.get(&d)).is_some_and(|s| {
                if method_def.is_some() {
                    !s.generics.is_empty()
                } else {
                    s.params.iter().any(|(_, _, ty)| generic(ty)) || generic(&s.ret)
                }
            });
            node.schema_call = method_def
                .or(callable_def)
                .and_then(|d| t.def(d).builtin.as_deref())
                .is_some_and(|n| {
                    matches!(
                        n,
                        "json.encode"
                            | "json.to_value"
                            | "json.decode"
                            | "json.decode_in"
                            | "json.from_value"
                            | "derive.schema_name"
                    )
                });
        }
        for (def, end) in &t.view_binding_last_uses {
            if let Some(node) = nodes.get_mut(end.0 as usize) {
                node.expired_views.push(*def);
            }
        }
        // Match the table traversal order used by release_dead_views.
        Self {
            nodes,
            missing: Node::default(),
        }
    }
    pub fn node(&self, id: NodeId) -> &Node {
        self.nodes.get(id.0 as usize).unwrap_or(&self.missing)
    }
}
fn generic(ty: &Ty) -> bool {
    match ty {
        Ty::Param(_) => true,
        Ty::Tuple(ts) | Ty::Adt { args: ts, .. } => ts.iter().any(generic),
        Ty::Array(_, t) | Ty::View { elem: t, .. } | Ty::Region { inner: t, .. } => generic(t),
        Ty::Fn { params, ret, .. } => params.iter().any(generic) || generic(ret),
        _ => false,
    }
}
