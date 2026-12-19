//! @ref LLP 0043.027.000#checked-plan — only the declaring block can
//! end a named slice loan. Nested bodies count as one enclosing use.
use crate::ir::{IrStmt, LocalDecl, PureExpr};
use crate::laws::ActiveLock;
use crate::local_reads::collect_read_locals_stmts;
use crate::types::{LocalId, Ty};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(crate) struct Groups(BTreeMap<LocalId, Vec<usize>>);

fn first_binding(locals: &[LocalDecl], body: &[IrStmt]) -> Option<(usize, LocalId)> {
    body.iter().enumerate().find_map(|(i, stmt)| {
        let IrStmt::Let { dst, .. } = stmt else {
            return None;
        };
        let l = &locals[dst.0 as usize];
        (!l.is_temp && matches!(l.ty, Ty::Slice { .. })).then_some((i, *dst))
    })
}

impl Groups {
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn record(&mut self, locals: &[LocalDecl], body: &[IrStmt], mut ends: Vec<usize>) {
        if !ends.is_empty()
            && let Some((first, id)) = first_binding(locals, body)
        {
            // The only modification before ownership checking is prepending
            // a lowered while guard. Keep offsets relative to an actual binder.
            ends.retain_mut(|end| {
                if *end <= first {
                    return false;
                }
                *end -= first;
                true
            });
            self.0.insert(id, ends);
        }
    }

    pub(crate) fn schedule(
        groups: Option<&Self>,
        projections: &crate::view_origins::Projections,
        locals: &[LocalDecl],
        body: &[IrStmt],
    ) -> Ends {
        let Some((first, ends)) = groups.and_then(|g| {
            let (first, id) = first_binding(locals, body)?;
            Some((first, g.0.get(&id)?))
        }) else {
            return Ends::default();
        };
        let suffix = &body[first..];
        if ends.last() != Some(&suffix.len()) {
            return Ends::default();
        }

        let mut stops = Vec::new();
        let mut reads = BTreeSet::new();
        let mut last = BTreeMap::<LocalId, usize>::new();
        let mut start = 0;
        // Only temporaries from these operations may transfer a shortening
        // loan to a name. Unknown producers and explicit locks stay lexical.
        let mut derived = BTreeSet::new();
        for stmt in body {
            if let Some((dst, src)) = projections.edge(stmt) {
                if !locals[src.0 as usize].is_temp || derived.contains(&src) {
                    derived.insert(dst);
                }
                continue;
            }
            match stmt {
                IrStmt::FixedAsSlice {
                    dst, array: owner, ..
                }
                | IrStmt::ArenaAsSlice {
                    dst, arena: owner, ..
                } if !locals[owner.0 as usize].is_temp => {
                    derived.insert(*dst);
                }
                _ => {}
            }
        }
        for &end in ends {
            reads.clear();
            collect_read_locals_stmts(&suffix[start..end], &mut reads, true);
            for &id in &reads {
                if matches!(locals[id.0 as usize].ty, Ty::Slice { .. }) {
                    last.insert(id, first + end);
                }
            }
            start = end;
        }
        // Slice bindings cannot be reassigned. Walk the definition edges
        // backwards once. A shared copy adds no lock but keeps the source
        // and all its ancestors alive through the last use of the copy.
        let mut boundaries = ends.iter().rev().peekable();
        let mut end = first + suffix.len();
        for (i, stmt) in suffix.iter().enumerate().rev() {
            while boundaries.peek().is_some_and(|&&n| n > i) {
                end = first + *boundaries.next().unwrap();
            }
            let (dst, src) = match stmt {
                IrStmt::Let {
                    dst,
                    value: PureExpr::Local(src, Ty::Slice { .. }, _),
                    ..
                } => {
                    if !locals[dst.0 as usize].is_temp && derived.contains(src) {
                        stops.push((last.get(dst).copied().unwrap_or(end), *dst));
                    }
                    (*dst, *src)
                }
                _ => match projections.edge(stmt) {
                    Some(edge) => edge,
                    None => continue,
                },
            };
            let until = last.get(&dst).copied().unwrap_or(end);
            let parent = last.entry(src).or_default();
            *parent = (*parent).max(until);
        }
        // Reverse declaration order at equal endpoints releases children first.
        stops.sort_by_key(|(at, _)| *at);
        stops.reverse();
        Ends(stops)
    }
}

#[derive(Default)]
pub(crate) struct Ends(Vec<(usize, LocalId)>);

impl Ends {
    pub(crate) fn release(
        &mut self,
        at: usize,
        locals: &[LocalDecl],
        locks: &mut Vec<ActiveLock>,
        floor: usize,
    ) {
        while self.0.last().is_some_and(|&(end, _)| end == at) {
            let (_, id) = self.0.pop().unwrap();
            release_chain(locals, locks, floor, id);
        }
    }
}

// Never consume a lock inherited from an enclosing scope, a surviving
// sibling or another named ancestor. Apply this to temporary cleanup too.
pub(crate) fn release_chain(
    locals: &[LocalDecl],
    locks: &mut Vec<ActiveLock>,
    floor: usize,
    mut id: LocalId,
) {
    while let Some(i) = locks[floor..].iter().rposition(|l| l.view == Some(id)) {
        if locks.iter().any(|l| l.root == id) {
            break;
        }
        id = locks.remove(floor + i).root;
        if !locals[id.0 as usize].is_temp {
            break;
        }
    }
}
