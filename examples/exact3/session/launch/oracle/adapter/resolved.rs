pub fn resolved(scene: &Tables, node: u32, property: &str) -> Result<Option<String>, String> {
    let mut children = Vec::new();
    let items: Vec<_> = scene
        .items
        .iter()
        .map(|item| {
            let first = u32::try_from(children.len()).unwrap();
            children.extend_from_slice(&item.children);
            k::SesLaunchItem {
                node: item.node.node,
                y: item.node.y.to_bits(),
                height: item.node.height.to_bits(),
                first,
                count: u32::try_from(item.children.len()).unwrap(),
            }
        })
        .collect();
    let rows: Vec<_> = TextColour::of(&scene.sides)
        .iter()
        .map(|(&key, (c, _))| k::SesLaunchColour {
            key,
            light: c.light,
        })
        .collect();
    let mut text = vec![0; property.len() + 352];
    let n = k::ses_launch_resolved(
        node,
        property.as_bytes(),
        &items,
        &children,
        &rows,
        &mut text,
    )
    .unwrap();
    match n {
        0 => Ok(None),
        -1 | -2 => panic!("malformed or short scene projection"),
        _ => {
            text.truncate(n.unsigned_abs() as usize);
            let value = String::from_utf8(text).unwrap();
            if n < 0 {
                Err(value)
            } else {
                Ok(Some(value))
            }
        }
    }
}
