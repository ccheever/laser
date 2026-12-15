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
    p.check()?;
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
    if u[9] != 0 {
        u[9] = p.text(std::str::from_utf8(&symbol[..u[9] as usize]).unwrap());
    }
    p.check()?;
    Ok(NavUpdate {
        row: u,
        pool: p.pool,
        children,
    })
}
