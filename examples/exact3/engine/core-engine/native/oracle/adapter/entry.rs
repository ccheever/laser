pub fn entry(
    host: &HostRow,
    pressed: bool,
    links: Option<NativeTables>,
) -> Result<DialogEntry, String> {
    let mut p = packet::Packet::new(Default::default());
    let props = &host.row.properties;
    let mut a = [0; 32];
    a[0] = host.node;
    a[8] = p.word(props, StringProperty::Id);
    a[10] = p.word(props, StringProperty::Label);
    a[12] = (props.carried().is_some() as u32) | ((pressed as u32) << 1);
    a[13] = p.word(props, StringProperty::RoleTokens);
    a[14] = p.column(props, PropId::Popover);
    a[15] = p.column(props, PropId::ContextPopover);
    a[28] = p.word(props, StringProperty::SemanticTag);
    a[29] = p.column(props, PropId::Closedby);
    a[30] = p.column(props, PropId::NavigationDetent);
    a[31] = p.column(props, PropId::NavigationGrabber);
    let mask = links.and_then(|l| l.dialog).is_some() as u32
        | ((links.and_then(|l| l.dialog_part).is_some() as u32) << 1);
    let mut b = [0; 32];
    match ce_native_abi::ce_dialog_entry(&a, &p.pool, mask, &mut b).map_err(|e| format!("{e:?}"))? {
        0 => (),
        10 => {
            return Err(format!(
                "closedby `{}` has no UIKit meaning; use none, closerequest or any",
                p.read(a[29])
            ))
        }
        11 => return Err("navigationGrabber needs visible, hidden or auto".into()),
        s => return Err(format!("dialog entry refused {s}")),
    }
    Ok(DialogEntry {
        root: (b[7] != 0).then(|| DialogRoot {
            id: props.string(StringProperty::Id),
            label: (b[10] != 0).then(|| p.read(b[10]).to_owned()),
            kind: b[7] - 1,
            commanded: b[25] != 0,
            closes: b[26],
            detents: p.read(b[11]).into(),
            grabber: b[27],
            popover: b[9] != 0,
        }),
        id: (b[24] != 0).then(|| p.read(b[24]).to_owned()),
        part: (b[12] & 1 != 0).then(|| (props.clone(), b[12] & 2 != 0)),
    })
}
