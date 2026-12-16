pub fn resolved(scene: &Tables, node: u32, property: &str) -> Result<Option<String>, String> {
    let mut view = k::SesLaunchView {
        node,
        ..Default::default()
    };
    let mut out = [0; 352];
    let mut colours = TextColour::of(&scene.sides).iter();
    // The only known names fit in ten bytes. A longer string is lent
    // by prefix and inserted in full at the diagnostic's K-owned hole.
    let name = &property.as_bytes()[..property.len().min(11)];
    loop {
        let row = match view.op {
            0 => None,
            1 | 3 => scene.items.get(view.at as usize).map(|i| {
                (
                    u64::from(i.node.node),
                    i.node.y.to_bits(),
                    i.node.height.to_bits(),
                )
            }),
            2 => scene.items[view.parent as usize]
                .children
                .get(view.child as usize)
                .map(|id| (u64::from(*id), 0, 0)),
            4 => colours.next().map(|(&key, (c, _))| (key, c.light, 0)),
            _ => unreachable!(),
        };
        let (key, y, height) = row.unwrap_or_default();
        let n =
            k::ses_launch_view(&mut view, name, row.is_some(), key, y, height, &mut out).unwrap();
        match n {
            1 => continue,
            0 => return Ok(None),
            -1 | -2 => unreachable!(),
            _ => {
                let mut bytes = out[..n.unsigned_abs() as usize].to_vec();
                if n > 0 {
                    return Ok(Some(String::from_utf8(bytes).unwrap()));
                }
                let pos = view.at as usize;
                insert_launch_field(&mut bytes, pos, property.as_bytes());
                return Err(String::from_utf8(bytes).unwrap());
            }
        }
    }
}
