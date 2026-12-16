use crate::cp_port::ffi as k;

pub fn needs_layout(p: &Plan) -> bool {
    k::cp_links_needs_layout(
        p.nodes.len().try_into().unwrap(),
        p.regions.len().try_into().unwrap(),
    )
    .unwrap()
}

impl RouteLinks {
    pub(crate) fn admits(
        &self,
        plan: &Plan,
        routes: &exact_core_eval::routes::Routes,
        value: &exact_plan::Value,
    ) -> bool {
        let location = self.location.map_or(u32::MAX, |_| 0);
        let mut last = 0;
        let mut reply = false;
        loop {
            last = k::cp_links_route(last, location, reply).unwrap();
            reply = match last {
                0 => return false,
                1 => return true,
                2 => (self.router)(plan, routes, value),
                3 => self.location.unwrap()(plan, routes, value),
                _ => unreachable!(),
            };
        }
    }
}

pub(crate) fn forest(
    program: &dyn core::any::Any,
) -> Result<&exact_core_regions::template::Forest, exact_core_eval::Trap> {
    Ok(forest_request(program, 0)?.unwrap())
}

fn kept_rows(program: &dyn core::any::Any) -> Option<u32> {
    forest_request(program, 1).unwrap()?.rows_region()
}

// Keep Any at the type boundary. K chooses None for rows and a
// malformed trap for render, occurrences and occurrence.
fn forest_request(
    program: &dyn core::any::Any,
    op: u32,
) -> Result<Option<&exact_core_regions::template::Forest>, exact_core_eval::Trap> {
    let typed = program.downcast_ref();
    match k::cp_links_forest(op, typed.is_some()).unwrap() {
        0 => Ok(Some(typed.unwrap())),
        1 => Ok(None),
        2 => Err(exact_core_eval::Trap::Malformed { pc: 0 }),
        _ => unreachable!(),
    }
}

use exact_plan::Value as V;

fn node(v: &V) -> (u32, u64, &[u8]) {
    match v {
        V::Number(n) => (0, n.to_bits(), &[]),
        V::Bool(x) => (1 + *x as u32, 0, &[]),
        V::Unit => (3, 0, &[]),
        V::Option(None) => (4, 0, &[]),
        V::Option(Some(_)) => (5, 0, &[]),
        V::List(xs) => (6, xs.len() as u64, &[]),
        V::Record(xs) => (7, xs.len() as u64, &[]),
        text => (8, 0, text.as_str().unwrap().as_bytes()),
    }
}

fn child(v: &V, index: usize) -> &V {
    match v {
        V::Option(Some(inner)) => inner,
        V::List(xs) | V::Record(xs) => &xs[index],
        _ => unreachable!(),
    }
}

pub(crate) fn held(a: &V, b: &V) -> bool {
    let mut loans = vec![(a, b)];
    let mut cursor = vec![0; 10];
    loop {
        let &(a, b) = loans.last().unwrap();
        let (left, x, s) = node(a);
        let (right, y, t) = node(b);
        match k::cp_links_compare(left, right, x, y, s, t, &mut cursor).unwrap() {
            0 => return false,
            1 => return true,
            2 => {
                let depth = cursor[0] as usize;
                let index = usize::try_from(cursor[2 * depth + 1]).unwrap();
                loans.truncate(depth);
                let (a, b) = loans[depth - 1];
                loans.push((child(a, index), child(b, index)));
            }
            3 => {
                // The ABI length is u32 even on a 64-bit host.
                let next = cursor.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > cursor.len(), "comparison cursor exhausted");
                cursor.resize(next, 0);
            }
            _ => unreachable!(),
        }
    }
}
