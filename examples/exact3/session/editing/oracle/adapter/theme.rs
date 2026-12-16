fn edit_theme(plan: &exact_plan::Plan) -> Vec<u8> {
    let mut bytes = Vec::new();
    for token in &plan.theme {
        let name = plan.str(token.name);
        let role = plan.str(token.role);
        bytes.push(token.kind);
        bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        bytes.extend(u32::try_from(role.len()).unwrap().to_le_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend(role.as_bytes());
    }
    bytes
}
