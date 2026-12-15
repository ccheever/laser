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
    a[12] |= 4 * (props.flag(PropId::Destructive as u16) == Some(true)) as u32;
    a[16] = p.word(props, StringProperty::Href);
    a[17] = p.column(props, PropId::Commandfor);
    a[18] = p.column(props, PropId::Popovertarget);
    a[19] = p.column(props, PropId::Popovertargetaction);
    a[20] = p.column(props, PropId::Command);
    a[21] = p.column(props, PropId::AlertPart);
    a[28] = p.word(props, StringProperty::SemanticTag);
    a[29] = p.column(props, PropId::Closedby);
    a[30] = p.column(props, PropId::NavigationDetent);
    a[31] = p.column(props, PropId::NavigationGrabber);
    p.check()?;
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
    Ok(DialogEntry(Payload::pack(2, &b, &p.pool, &[], &[])))
}
