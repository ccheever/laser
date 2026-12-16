use crate::derives_k::web_derives_field_part;
const FIELD_PART: usize = 1024 * 1024;

fn autofill(value: &str, sensitive: bool) -> bool {
    if value.len() > FIELD_PART {
        return field_parts(value, 1, sensitive as u8, FIELD_PART);
    }
    crate::derives_k::web_derives_field(value.as_bytes(), 1, sensitive as u8).unwrap() == 1
}
fn password(value: &str) -> bool {
    if value.len() > FIELD_PART {
        return field_parts(value, 0, 0, FIELD_PART);
    }
    crate::derives_k::web_derives_field(value.as_bytes(), 0, 0).unwrap() == 1
}

fn excluded(plan: &Plan) -> Result<Vec<bool>, String> {
    let probe = Plan::new(plan);
    let mut handlers = Vec::new();
    let table = view(plan);
    for (site, node) in plan.nodes.iter().enumerate() {
        if !node.handlers.is_empty() && sensitive(&table, &probe, site, &node) {
            handlers.extend(node.handlers.iter().map(|h| handler_row(&table, h.0)[0]));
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
fn sensitive(table: &View, plan: &Plan, site: usize, node: &exact_plan::NodesRow) -> bool {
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
        let Some((binding, _)) = property_row(table, plan, site, id) else {
            return false;
        };
        let classify = |value: Option<&str>| {
            if let Some(text) = value.filter(|s| s.len() > FIELD_PART) {
                // Only eligible type and autocomplete bindings reach this closure.
                return field_parts(text, prop as u8, 1, FIELD_PART);
            }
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
                Err(failure(0))
            } else {
                Ok(String::new())
            }
        });
        found || (result.is_err() && classify(None))
    };
    (kind != 2 && property(PropId::Type, 0)) || property(PropId::Autocomplete, 1)
}

use crate::shared_plan_view::{view, View, NONE};

fn property_row(
    table: &View,
    plan: &exact_plan::Plan,
    site: usize,
    id: PropId,
) -> Option<(exact_plan::BindingsRow, u32)> {
    let packed = crate::derives_k::web_derives_property(
        &table.nodes,
        &table.bindings,
        &plan.code,
        site as u32,
        id as u32,
    )
    .unwrap();
    if packed == -1 {
        return None;
    }
    Some((
        plan.binding(exact_plan::BindingsId((packed >> 32) as u32)),
        packed as u32,
    ))
}

fn handler_row(table: &View, id: u32) -> [u32; 3] {
    let mut row = [0; 3];
    assert_eq!(
        crate::derives_k::web_derives_handler(&table.handlers, id, &mut row).unwrap(),
        3
    );
    row
}

fn failure(tag: u32) -> String {
    let mut message = vec![0; 80];
    let n = crate::derives_k::web_derives_failure(tag, &mut message).unwrap();
    message.truncate(n.try_into().unwrap());
    String::from_utf8(message).unwrap()
}
