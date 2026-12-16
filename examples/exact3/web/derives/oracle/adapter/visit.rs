fn autofill(value: &str, sensitive: bool) -> bool {
    crate::derives_k::web_derives_field(value.as_bytes(), 1, sensitive as u8).unwrap() == 1
}
fn password(value: &str) -> bool {
    crate::derives_k::web_derives_field(value.as_bytes(), 0, 0).unwrap() == 1
}

fn excluded(plan: &Plan) -> Result<Vec<bool>, String> {
    let probe = Plan::new(plan);
    let mut handlers = Vec::new();
    for (site, node) in plan.nodes.iter().enumerate() {
        if !node.handlers.is_empty() && sensitive(&probe, site, &node) {
            handlers.extend(node.handlers.iter().map(|h| plan.handler(h).action.0));
        }
    }
    if handlers.is_empty() {
        return Ok(Vec::new());
    }
    let mut graph = Graph::new(plan, false)?;
    let mut actions = Vec::new();
    let mut writes = Vec::new();
    for (a, ids) in plan.actions.iter().zip(&graph.actions) {
        actions.extend([
            ids.params as u32,
            ids.frame as u32,
            writes.len() as u32,
            a.writes.len,
        ]);
        writes.extend(a.writes.iter().map(|w| plan.write(w).slot.0));
    }
    let mut mask = vec![0; graph.edges.len()];
    let count =
        crate::derives_k::web_derives_seeds(&handlers, &actions, &writes, &mut mask).unwrap();
    let seeds = mask
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| (v != 0).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(usize::try_from(count).unwrap(), seeds.len());
    graph.walk(plan)?;
    let mut marked = graph.close(&seeds)?;
    marked.truncate(plan.slots.len());
    Ok(marked)
}

fn sink_rows(graph: &Graph) -> Vec<u32> {
    let mut rows = Vec::new();
    for &(sink, v) in &graph.sinks {
        rows.extend(match sink {
            Sink::Route { action, pc } => [0, action as u32, pc as u32, 0],
            Sink::Resource(id) => [1, id as u32, 0, 0],
            Sink::Mutation {
                action,
                mutation,
                source,
            } => [2, action as u32, mutation as u32, source.0],
            Sink::Property { site, property } => [3, site as u32, property as u32, 0],
        });
        rows.push(v as u32);
    }
    rows
}

// Only the expression owner can drive finite lowering on the live plan.
// Feed each completion to K as it arrives to preserve short circuiting.
fn sensitive(plan: &Plan, site: usize, node: &exact_plan::NodesRow) -> bool {
    let kind = if node.node_type == NodeType::TextInput as u8 {
        3
    } else {
        match crate::projection::nodes::plan_element(plan, node) {
            Ok((tag, _)) if tag == "select" => 2,
            Ok((tag, _)) if tag != "input" => return false,
            _ => 1,
        }
    };
    let property = |id, prop: u32| {
        let Some(binding) = props::binding(plan, site, id) else {
            return false;
        };
        let classify = |value: Option<&str>| {
            let bytes = value.unwrap_or_default().as_bytes();
            let row = [
                0,
                prop + 2 * value.is_none() as u32,
                0,
                u32::try_from(bytes.len()).unwrap(),
            ];
            let mut marked = [0];
            match crate::derives_k::web_derives_first_sensitive(
                &[kind],
                &row,
                bytes,
                0,
                &mut marked,
            )
            .unwrap()
            {
                0 => true,
                1 => false,
                n => panic!("invalid site classification {n}"),
            }
        };
        let mut scope = props::site_scope(plan, node.parent, node.arm);
        scope.finite_items = true;
        let mut found = false;
        let result = crate::expr::finite(plan, binding.expr, &scope, &mut |value| {
            found = classify(value.as_str());
            if found {
                Err("field can be sensitive".into())
            } else {
                Ok(String::new())
            }
        });
        found || (result.is_err() && classify(None))
    };
    (kind != 2 && property(PropId::Type, 0)) || property(PropId::Autocomplete, 1)
}
