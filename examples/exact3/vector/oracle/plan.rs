use exact_plan::{NodesId, Opcode, Plan};
include!(env!("CONSTANT"));

fn plan_inputs(p: &Plan) {
    for r in p.regions.iter().filter(|r| r.parent.is_some()) {
        capture_region(p,&r);
    }
    let mut nodes = vec![];
    let mut children = vec![vec![]; p.nodes.len()];
    let mut roots = vec![];
    for i in 0..u32::try_from(p.nodes.len()).expect("length exceeds u32") {
        let node = p.node(NodesId(i));
        nodes.extend([node.parent.map_or(u32::MAX, |p| p.0), node.order, u32::from(node.node_type)]);
        if let Some(parent) = node.parent {
            children[parent.0 as usize].push((node.order, i));
        }
        if exact_svg_parse::NodeType::from_wire(node.node_type) == Some(exact_svg_parse::NodeType::Svg) {
            roots.push(i);
        }
        for id in node.bindings.iter() {
            let expr = p.binding(id).expr;
            let code = p.read_code(p.code(expr)).0;
            let mut answer = vec![];
            match value(p, expr) {
                Value::Bound => answer.push(0),
                Value::Num(v) => {
                    answer.push(1);
                    answer.extend(v.to_le_bytes());
                }
                Value::Bool(b) => answer.extend([2,b as u8]),
                Value::Str(s) => {
                    let id = u32::from_le_bytes(code[1..5].try_into().unwrap());
                    assert_eq!(p.str(exact_plan::StrId(id)),s);
                    answer.push(3);
                    answer.extend(id.to_le_bytes());
                }
            }
            emit("constant",code,&answer);
        }
    }
    let mut result = vec![u32::try_from(roots.len()).expect("length exceeds u32")];
    result.extend(roots);
    for mut group in children {
        group.sort();
        result.push(u32::try_from(group.len()).expect("length exceeds u32"));
        result.extend(group.into_iter().map(|(_,i)| i));
    }
    emit("plan",&words(&nodes),&words(&result));
}


include!(concat!(env!("work"), "/regions.rs"));

fn capture_region(p: &Plan, r: &exact_plan::RegionsRow) {
    use exact_plan::RegionKind;
    let key = match value(p, r.key) { Value::Str(s) => Some(s), _ => None };
    let expected = original_reason(p, r);
    let mut input = vec![r.kind as u8, key.is_some() as u8];
    let text = key.unwrap_or_default().as_bytes();
    input.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
    input.extend(text);
    let needs = !matches!((r.kind, key), (RegionKind::Each, _) | (RegionKind::When, Some(_)));
    input.push(needs as u8);
    if needs { input.extend(operand(p,r.subject).as_bytes()); }
    emit("region",&input,expected.as_bytes());
}
