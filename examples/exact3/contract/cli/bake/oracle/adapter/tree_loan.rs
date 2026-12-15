use exact_plan::Plan;

pub fn pack(p: &Plan) -> Vec<u8> {
    let mut b = Vec::new();
    for n in [
        p.nodes.len(),
        p.regions.len(),
        p.component_uses.len(),
        p.component_slots.len(),
        p.slots.len(),
    ] {
        b.extend(u32::try_from(n).unwrap().to_le_bytes());
    }
    let mut item = |parent: Option<exact_plan::NodesId>,
                    arm: Option<exact_plan::ArmsId>,
                    order: u32,
                    kind: u32| {
        for word in [
            parent.map_or(!0, |x| x.0),
            arm.map_or(!0, |x| x.0),
            order,
            kind,
        ] {
            b.extend(word.to_le_bytes());
        }
    };
    for x in p.nodes.iter() {
        item(x.parent, x.arm, x.order, 0)
    }
    for x in &p.regions {
        item(x.parent, x.arm, x.order, x.kind as u32)
    }
    for x in &p.component_uses {
        item(x.parent, x.arm, x.order, 0)
    }
    for x in &p.component_slots {
        item(x.parent, x.arm, x.order, 0)
    }
    for x in &p.slots {
        b.extend(x.owner.map_or(!0, |x| x.0).to_le_bytes());
    }
    b
}
