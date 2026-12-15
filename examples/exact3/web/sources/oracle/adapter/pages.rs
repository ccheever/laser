use super::*;

pub(crate) fn order_gates(plan: &Plan, head: &mut String, runtime: String) -> Checked<String> {
    let order = exact_core_engine::resource_evaluation_order(plan)?
        .into_iter()
        .map(|i| u32::try_from(i).unwrap())
        .collect::<Vec<_>>();
    let flag = keyed(plan) as u8;
    let apply = |s: &str, part| {
        write_k(s.len(), |out| {
            k::web_sources_order_gates(s.as_bytes(), &order, flag, part, out)
        })
    };
    *head = apply(head, 1)?;
    apply(&runtime, 0)
}

pub(crate) fn page_helpers(app: bool) -> String {
    write_k(9000, |out| k::web_sources_page_helpers(app as u8, out)).unwrap()
}

fn projection_checks(plan: &Plan, resource: exact_plan::ResourcesId) -> String {
    let rows = plan
        .derives
        .iter()
        .flat_map(|d| {
            [
                d.body.offset,
                d.body.len,
                d.owner.map_or(u32::MAX, |a| a.0),
                d.unsettled as u32,
                d.ty.0,
            ]
        })
        .collect::<Vec<_>>();
    let pages = plan
        .resource_pages
        .iter()
        .map(|p| p.resource.0)
        .collect::<Vec<_>>();
    let types = plan
        .types
        .iter()
        .flat_map(|t| {
            [
                t.kind as u32,
                t.elem.map_or(u32::MAX, |e| e.0),
                t.fields.start,
                t.fields.len,
            ]
        })
        .collect::<Vec<_>>();
    let resources = plan
        .resources
        .iter()
        .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len])
        .collect::<Vec<_>>();
    let fields = plan.fields.iter().map(|f| f.ty.0).collect::<Vec<_>>();
    let mut views = vec![];
    for (i, derive) in plan.derives.iter().enumerate() {
        let mut v = [0; 4];
        let found = k::project::plan_code_project(
            &plan.code, true, i as u32, &rows, &pages, &resources, &types, &fields, &mut v,
        )
        .unwrap();
        assert!(found <= 1);
        if found == 1 {
            let max = plan.list_maximum(derive.ty);
            views.extend([v[0], v[1], max.is_some() as u32, max.map_or(0, |m| m.get())]);
        }
    }
    write_k(128, |out| {
        k::web_sources_projection_checks(resource.0, &views, out)
    })
    .unwrap()
}

pub(crate) fn row(plan: &Plan, page: &exact_plan::ResourcePagesRow) -> Checked<String> {
    let row = plan.resource(page.resource);
    let name = plan.str(row.source);
    let id = k::web_sources_element(plan.type_(row.ty).elem.map_or(u32::MAX, |ty| ty.0)).unwrap();
    if id < 0 {
        return Err(write_k(128, |out| k::web_sources_error(id, out))?);
    }
    let elem = TypesId(id as u32);
    let gate = gates(plan, row)?.into_iter().next().unwrap_or_default();
    let checks = projection_checks(plan, page.resource);
    let query = request_expr(plan, page.query_key_expr)?;
    let next = request_expr(plan, page.next_expr)?;
    let app = crate::app_data::esm::resource(plan, row);
    let (source, args, origin, input) = if app {
        (
            0,
            crate::app_data::esm::arguments(plan, row)?,
            "",
            "v".to_owned(),
        )
    } else {
        let i = source_index(plan, name, true)?;
        let f = &plan.fetches[i];
        (
            i as u32,
            arguments(plan, row)?,
            plan.str(f.origin),
            selected(plan, f.pointer, "v"),
        )
    };
    let decode = decode_reply(plan, elem, &input, Some(plan.str(row.name)), true)?;
    let decode = crate::admission::auth::seen(plan, row, decode);
    write_k(1024, |out| {
        k::web_sources_paginated_row(
            page.max_pages as u32,
            source,
            app as u8,
            name.as_bytes(),
            origin.as_bytes(),
            checks.as_bytes(),
            gate.as_bytes(),
            query.as_bytes(),
            args.as_bytes(),
            next.as_bytes(),
            decode.as_bytes(),
            out,
        )
    })
}

pub(super) fn members(gates: &mut String, app: bool) -> Checked<()> {
    *gates = write_k(gates.len(), |out| {
        k::web_sources_members(gates.as_bytes(), app as u8, out)
    })?;
    Ok(())
}

pub(super) fn wire(runtime: String, keyed: bool, app: bool) -> Checked<String> {
    write_k(runtime.len() + 10000, |out| {
        k::web_sources_pages_emit(runtime.as_bytes(), keyed as u8, app as u8, out)
    })
}

#[cfg(test)]
#[path = "sources_pages_tests.rs"]
mod tests;
