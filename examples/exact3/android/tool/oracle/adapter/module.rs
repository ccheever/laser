fn at_manifest(
    base: &str,
    contributions: &[exact_module_schema::BundleContribution],
) -> Result<String> {
    use exact_module_schema::BundleContribution::*;
    fn frame(packet: &mut Vec<u8>, value: &str) {
        packet.extend_from_slice(&u32::try_from(value.len()).unwrap().to_le_bytes());
        packet.extend_from_slice(value.as_bytes());
    }
    let mut packet = Vec::new();
    frame(&mut packet, base);
    for contribution in contributions {
        match contribution {
            AndroidPermission { name } => {
                packet.push(1);
                frame(&mut packet, name);
            }
            AndroidManifestFragment { path, xml } => {
                packet.push(2);
                frame(&mut packet, path);
                frame(&mut packet, xml);
            }
            _ => packet.push(0),
        }
    }
    let mut output = vec![0; packet.len()];
    loop {
        let n = ffi::ms_assemble_android_manifest(&packet, &mut output).unwrap();
        match n {
            -1 => {
                let next = (output.len() * 2).max(1).min(u32::MAX as usize);
                assert!(next > output.len(), "K output exceeds the u32 slice limit");
                output.resize(next, 0)
            }
            -2 => return Err("invalid Android manifest packet".into()),
            n if n < 0 => {
                return Err(String::from_utf8(output[..(-3 - n) as usize].to_vec()).unwrap())
            }
            n => return Ok(String::from_utf8(output[..n as usize].to_vec()).unwrap()),
        }
    }
}

fn at_node_kinds(plan: &exact_plan::Plan) -> Vec<u8> {
    plan.nodes.iter().map(|node| node.node_type).collect()
}
