use crate::expr_k as dataset_k;
#[path = "shared_plan_view.rs"]
mod shared;

fn plan_query(plan: &Plan, mode: u32, prop: u32, codes: &[Code]) -> (u32, Vec<u32>) {
    let c = shared::code(plan);
    // The two single-purpose walks have no view roots. In particular
    // a code read during baking must not request the bake recursively.
    let (v, baked) = if mode == 1 || mode == 2 {
        (shared::view(plan), shared::baked(plan.regions.len(),
            plan.baked_arms().iter().map(|(r, &i)| (r.0 as usize, i))))
    } else {
        (shared::View::default(), vec![])
    };
    let given = codes.iter().copied().map(shared::pack).collect::<Vec<_>>();
    let mut capacity = 64;
    let mut ends = vec![0; plan.resources.len()];
    loop {
        let mut roots = vec![0; capacity];
        let mut ranges = vec![0; capacity];
        let mut stack = vec![0; capacity];
        let mut dst = vec![0; capacity];
        let n = dataset_k::web_dataset_plan(mode, prop, c.router, &plan.code,
            &v.nodes, &v.regions, &v.arms, &v.bindings, &v.handlers, &v.actions, &baked,
            &c.derives, &c.args, &c.pages, &c.resources, &c.init, &given,
            &mut roots, &mut ranges, &mut ends, &mut stack, &mut dst).unwrap();
        if n == -1 {
            capacity = capacity.checked_mul(2).unwrap();
            continue;
        }
        let size = u32::try_from(n).expect("invalid plan");
        if mode != 3 { return (size, vec![]); }
        return (size, dst[..size as usize].iter().map(|&i| i.try_into().unwrap()).collect());
    }
}

pub(crate) fn reached_inputs(plan: &Plan, codes: &[Code]) -> Vec<u32> {
    plan_query(plan, 3, 0, codes).1
}

fn dataset_reads_runtime(plan: &Plan, code: Code) -> bool {
    plan_query(plan, 0, 0, &[code]).0 != 0
}

pub(crate) fn guarded_dataset_resources(plan: &Plan) -> bool {
    plan_query(plan, 1, exact_kernel_style::PropId::Dataset as u32, &[]).0 != 0
}

pub(crate) fn guard_resource_turn(plan: &Plan, js: &mut String, runtime: String, finite: bool) -> Checked<String> {
    let flags = plan_query(plan, 2, exact_kernel_style::PropId::Text as u32, &[]).0;
    let slots = crate::resource::slots(plan).len().try_into().unwrap();
    js.push_str(&dataset_k::write(|out| dataset_k::web_dataset_turn(slots, finite, flags & 1 != 0, out).unwrap()).unwrap());
    let count = plan.resources.len().try_into().unwrap();
    let mut capacity = runtime.len().checked_add(256).unwrap();
    loop {
        let mut dst = vec![0; capacity];
        let n = dataset_k::web_dataset_guard_runtime(runtime.as_bytes(), count, flags & 1 != 0,
            flags & 2 != 0, &mut vec![0; capacity], &mut vec![0; capacity], &mut dst).unwrap();
        if n == -1 {
            capacity = capacity.checked_mul(2).unwrap();
            continue;
        }
        if n < 0 {
            return Err(dataset_k::write(|out| dataset_k::web_dataset_turn_error(n, out).unwrap()).unwrap());
        }
        dst.truncate(n.try_into().unwrap());
        return Ok(String::from_utf8(dst).unwrap());
    }
}
