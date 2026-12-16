fn cd_default(index: u32) -> String {
    let mut dst = [0; 32];
    let n = crate::k::cd_host_default_text(index, &mut dst).unwrap();
    Value::from_bytes(&dst[..n as usize]).unwrap().text().into()
}

fn code<'a>(plan: &'a Plan, row: &ResourcesRow) -> &'a [u8] {
    row.args
        .iter()
        .next()
        .map_or(&[], |i| plan.code(plan.arg(i).expr))
}

fn selectors(plan: &Plan, names: &mut Vec<u8>) -> Option<(Vec<u32>, Vec<u32>, Vec<u8>)> {
    let mut strings = vec![];
    for s in plan.strings.iter() {
        strings.push(u32::try_from(names.len()).ok()?);
        crate::cd_text(names, s);
    }
    let mut rows = vec![];
    let mut pool = vec![];
    for r in &plan.resources {
        let c = code(plan, r);
        rows.extend([
            strings[r.source.0 as usize],
            r.each.len,
            r.args.len,
            pool.len().try_into().ok()?,
            c.len().try_into().ok()?,
            r.ty.0,
        ]);
        pool.extend(c);
    }
    Some((rows, strings, pool))
}
pub fn plan_reads_surface(plan: &Plan, name: &str) -> bool {
    let mut names = vec![];
    let Some((rows, strings, pool)) = selectors(plan, &mut names) else {return false};
    crate::k::cd_plan_reads_surface(&rows, &strings, &names, &pool, name.as_bytes()).unwrap()
}
pub fn validate_surface_record(plan: &Plan, name: &str, text: &str) -> bool {
    let (types, fields, mut names) = crate::cd_tables(plan);
    let Some((rows, strings, pool)) = selectors(plan, &mut names) else {return false};
    crate::cd_output(|dst| Some(crate::k::cd_validate_surface_status(
        &rows,
        &strings,
        &types,
        &fields,
        &names,
        &pool,
        name.as_bytes(),
        text.as_bytes(),
        dst,
    ).unwrap())).is_some()
}
pub fn surface_name<'a>(plan: &'a Plan, row: &ResourcesRow) -> Option<&'a str> {
    let id = crate::k::cd_host_surface_name(row.args.len, code(plan, row)).unwrap();
    (id != u32::MAX).then(|| plan.str(StrId(id)))
}
pub fn is_host_resource(source: &str) -> bool {
    crate::k::cd_host_is_host_resource(source.as_bytes()).unwrap()
}
pub(crate) fn host_shape(plan:&Plan,ty:TypesId,window:bool)->Option<(Vec<u8>,u32)> {
    let (types,fields,names)=crate::cd_tables(plan);
    let mut maximum=0;
    let schema=crate::cd_output(|dst|{
        let packed=crate::k::cd_host_shape(&types,&fields,&names,ty.0,window,dst).unwrap();
        maximum=(packed>>32) as u32;
        Some((packed & u64::from(u32::MAX)) as u32)
    })?;
    Some((schema,maximum))
}

fn platform_name()->&'static str {
    if cfg!(target_os="ios"){return "ios";}
    if cfg!(target_os="macos"){return "macos";}
    if cfg!(target_os="android"){return "android";}
    #[cfg(all(not(target_arch="wasm32"),not(exact_core_no_std)))]
    {std::env::consts::OS}
    // On wasm the original match falls through to Page::field.
    #[cfg(target_arch="wasm32")]
    {"web"}
    #[cfg(all(not(target_arch="wasm32"),exact_core_no_std))]
    {""}
}
pub fn reads_window(plan: &Plan, row: &ResourcesRow, change: Option<(Page, Page)>) -> bool {
    let (old, next) = change.unwrap_or_default();
    crate::k::cd_host_reads_window(
        plan.str(row.source).as_bytes(),
        &host_shape(plan,row.ty,true).unwrap_or_default().0,
        change.is_some(),
        old.bits(),
        next.bits(),
    )
    .unwrap()
}
pub fn project(plan: &Plan, row: &ResourcesRow, facts: &HostFacts) -> Option<Value> {
    dispatch(0, plan, row, facts)
}
pub fn project_with_page(plan: &Plan, row: &ResourcesRow, facts: &HostFacts) -> Option<Value> {
    dispatch(1, plan, row, facts)
}
pub fn project_page(plan: &Plan, row: &ResourcesRow, facts: &HostFacts) -> Option<Value> {
    dispatch(2, plan, row, facts)
}
fn dispatch(tag: u32, plan: &Plan, row: &ResourcesRow, f: &HostFacts) -> Option<Value> {
    let route = crate::k::cd_host_route(
        tag,
        row.each.len,
        row.args.len,
        plan.str(row.source).as_bytes(),
    )
    .unwrap();
    let (schema,maximum)=if matches!(route,1|2|5) {host_shape(plan,row.ty,false)?} else {Default::default()};
    let dst=crate::cd_output(|dst| Some(match route {
        1 => crate::k::cd_project_time(
            &schema,
            f.locale.as_bytes(),
            f.format_locale.as_bytes(),
            f.resolved_locale.as_bytes(),
            f.time_zone.as_bytes(),
            f.epoch_at_zero.to_bits(),
            f.utc_offset.to_bits(),
            f.seed.to_bits(),
            dst,
        ),
        2 => {
            let d = &f.delivery;
            let mut interpreted = u32::try_from(d.interpreted.len())
                .ok()?
                .to_le_bytes()
                .to_vec();
            for text in &d.interpreted {
                crate::cd_text(&mut interpreted, text)
            }
            crate::k::cd_project_delivery(
                &schema,
                d.stream.as_bytes(),
                d.sunset.as_bytes(),
                d.compatibility_id.as_bytes(),
                d.version.as_bytes(),
                d.build_number.as_bytes(),
                &interpreted,
                d.seq,
                d.embedded_seq,
                d.staged,
                maximum,
                dst,
            )
        }
        3 => {
            let (types, fields, names) = crate::cd_tables(plan);
            let text = f.activities_json.as_deref();
            crate::k::cd_project_activities(
                text.unwrap_or_default().as_bytes(),
                &types,
                &fields,
                &names,
                row.ty.0,
                text.is_none(),
                f.activities_linked,
                dst,
            )
        }
        4 => {
            let (types, fields, names) = crate::cd_tables(plan);
            let mut keys = Vec::new();
            for key in f.surfaces.keys() {
                crate::cd_text(&mut keys, key);
            }
            let i = crate::k::cd_surface_slot(&keys, surface_name(plan, row)?.as_bytes()).unwrap();
            let text = f.surfaces.values().nth(i as usize).map(String::as_str);
            crate::k::cd_project_surface(
                text.unwrap_or_default().as_bytes(),
                &types,
                &fields,
                &names,
                row.ty.0,
                text.is_none(),
                false,
                dst,
            )
        }
        5 => {
            #[cfg(exact_host_appkit)]
            let window = f.window_name.as_deref().unwrap_or("main");
            #[cfg(not(exact_host_appkit))]
            let window = "";
            crate::k::cd_project_page(
                &schema,
                platform_name().as_bytes(),
                window.as_bytes(),
                f.window_page.unwrap_or_default().bits(),
                dst,
            )
        }
        _ => return None,
    }
    .unwrap()))?;
    Value::from_bytes(&dst).ok()
}
