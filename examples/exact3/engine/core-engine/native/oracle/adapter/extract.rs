pub fn extract(
    host: &HostRow,
    site: Site,
    control: &str,
    children: Option<Vec<u32>>,
) -> Result<NavUpdate, String> {
    let mut p = packet::Packet::new(Default::default());
    let props = &host.row.properties;
    let a = [
        host.node,
        site.node_type as u32,
        p.word(props, StringProperty::RoleTokens),
        props.heading_level().unwrap_or(0),
        p.text(control),
        p.word(props, StringProperty::SemanticTag),
        p.word(props, StringProperty::Href),
        p.column(props, PropId::Popover),
        p.word(props, StringProperty::NavigationBar),
        host.row.layout.is_some_and(|l| l.display == Display::None) as u32,
        host.row.layout.map_or(0, |l| l.appearance as u32),
        (props.flag(PropId::Disabled as u16) == Some(true)) as u32,
        site.press as u32,
        p.column(props, PropId::Popovertarget),
        p.column(props, PropId::Commandfor),
        p.word(props, StringProperty::Id),
        p.word(props, StringProperty::NavigationKey),
        p.word(props, StringProperty::NavigationScroll),
        p.word(props, StringProperty::NavigationBack),
        p.word(props, StringProperty::ImageSource),
    ];
    let mut u = [0; 32];
    let mut symbol = vec![0; p.pool.len() + 64];
    loop {
        match ce_native_abi::ce_navigation_extract(&a, &p.pool, &mut u, &mut symbol)
            .map_err(|e| format!("{e:?}"))?
        {
            0 => break,
            1 => symbol.resize(symbol.len() * 2, 0),
            5 => {
                return Err(format!(
                    "navigationBar `{}` is unknown; use auto, none or transparent",
                    p.read(a[8])
                ))
            }
            s => return Err(format!("navigation entry refused {s}")),
        }
    }
    let text = |h| (h != 0).then(|| p.read(h).to_owned());
    Ok(NavUpdate {
        facts: u[3],
        children,
        name: text(u[7]),
        scrolls: u[4] != 0,
        disabled: u[8] != 0,
        symbol: (u[9] != 0).then(|| String::from_utf8(symbol[..u[9] as usize].to_vec()).unwrap()),
        route: (u[10] != 0).then(|| NavRoute {
            node: u[0],
            mode: u[11],
            key: (u[12] != 0).then_some((u64::from(u[13]) << 32) | u64::from(u[14])),
            back: text(u[15]),
            scroll_selector: text(u[16]),
        }),
    })
}
