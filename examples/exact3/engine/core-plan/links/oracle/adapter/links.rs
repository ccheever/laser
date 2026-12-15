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
        match k::cp_links_admits((self.router)(plan, routes, value), location).unwrap() {
            0 => false,
            1 => true,
            2 => self.location.unwrap()(plan, routes, value),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn forest(
    program: &dyn core::any::Any,
) -> Result<&exact_core_regions::template::Forest, exact_core_eval::Trap> {
    let typed = program.downcast_ref();
    match k::cp_links_forest(0, typed.is_some()).unwrap() {
        0 => Ok(typed.unwrap()),
        2 => Err(exact_core_eval::Trap::Malformed { pc: 0 }),
        _ => unreachable!(),
    }
}

// Injective preorder transport. Keep the raw number bits in a second
// stream so the boundary does no floating point comparisons.
fn flatten(root: &exact_plan::Value) -> (Vec<u8>, Vec<u64>) {
    use exact_plan::Value as V;
    let mut shape = Vec::new();
    let mut nums = Vec::new();
    let mut stack = vec![root];
    while let Some(v) = stack.pop() {
        match v {
            V::Number(n) => {
                shape.push(0);
                nums.push(n.to_bits());
            }
            V::Bool(x) => shape.push(1 + *x as u8),
            V::Unit => shape.push(3),
            V::Option(None) => shape.push(4),
            V::Option(Some(child)) => {
                shape.push(5);
                stack.push(child);
            }
            V::List(xs) | V::Record(xs) => {
                shape.push(if matches!(v, V::List(_)) { 6 } else { 7 });
                shape.extend((xs.len() as u64).to_le_bytes());
                stack.extend(xs.iter().rev());
            }
            other => {
                let text = other.as_str().unwrap();
                shape.push(8);
                shape.extend((text.len() as u64).to_le_bytes());
                shape.extend(text.as_bytes());
            }
        }
    }
    (shape, nums)
}

pub(crate) fn held(a: &exact_plan::Value, b: &exact_plan::Value) -> bool {
    let (sa, na) = flatten(a);
    let (sb, nb) = flatten(b);
    k::cp_links_held(&sa, &sb, &na, &nb).unwrap()
}
