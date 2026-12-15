#[cfg(test)]
pub(super) fn probe_visits(out: &mut Vec<serde_json::Value>) {
    let src = "routes nav\n  home \"/\" render=build\n  away \"/away\" render=build\n  notfound render=build\ncomponent App\n  view\n    text \"Hello\"\n";
    let mut compiled = contract::compile(src).unwrap();
    let routes = compiled.routes.iter().map(|r| r.name.0).collect::<Vec<_>>();
    let name = routes[1];
    let scope = Scope::default()
        .with(None, None, false)
        .in_region(0)
        .with(None, None, false)
        .in_region(1);
    let mut exprs = vec![
        vec![],
        vec![40],
        vec![10, 1, 0, 40],
        vec![10, 1, 0, 12, 1, 0, 40],
    ];
    for d in [0, 1, 2] {
        for id in [name, u32::MAX] {
            let mut lit = vec![2];
            lit.extend(id.to_le_bytes());
            for field in [0, 1] {
                let item = vec![10, d, 0, 12, field, 0];
                for suffix in [
                    vec![21, 40],
                    vec![22, 40],
                    vec![21, 40, 40],
                    vec![33, 34, 40],
                    vec![33, 3, 40],
                    vec![27, 36, 37, 38, 0, 0, 39, 40],
                ] {
                    exprs.push([item.clone(), lit.clone(), suffix.clone()].concat());
                    exprs.push([lit.clone(), item.clone(), suffix].concat());
                }
            }
        }
    }
    for code in exprs {
        let c = Code {
            offset: 0,
            len: code.len() as u32,
        };
        compiled.code = code.into();
        let plan = Plan::new(&compiled);
        for visit in [RegionsId(0), RegionsId(1)] {
            let guard = name_guard(&plan, c, &scope, visit).map_or(-1, |d| d as i64);
            let named = visit_name(&plan, c, &scope, visit)
                .map_or(0, |(d, _)| ((d + 1) << 32) | name as u64);
            out.push(serde_json::json!([
                7,
                visit.0,
                plan.code(c),
                routes,
                guard,
                named
            ]));
        }
    }
}

#[cfg(test)]
pub(super) fn generated_visit(
    plan: &Plan,
    c: Code,
    scope: &Scope,
    routes: &[u32],
    v: u32,
    i: usize,
) {
    use crate::web_k as k;
    let visit = RegionsId(v);
    let data = plan.code(c);
    let guard = name_guard(plan, c, scope, visit).map_or(-1, |d| d as i64);
    let named = visit_name(plan, c, scope, visit).map_or(0, |(d, s)| {
        let id = *routes
            .iter()
            .find(|&&id| crate::resource::quote(plan.str(exact_plan::StrId(id))) == s)
            .unwrap();
        ((d + 1) << 32) | id as u64
    });
    assert_eq!(
        k::web_bindings_name_guard(data, &[2, 1], v).unwrap(),
        guard,
        "{i}: {data:?}"
    );
    assert_eq!(
        k::web_bindings_visit_name(data, &[2, 1], routes, v).unwrap(),
        named,
        "{i}: {data:?}"
    );
}
