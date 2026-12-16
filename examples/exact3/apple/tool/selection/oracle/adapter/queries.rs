pub fn required_inputs(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_required_inputs(&v.nodes, plan.timers.len().try_into().unwrap())
        .expect("K required inputs")
}

pub fn literal_string(plan: &exact_plan::Plan, expr: exact_plan::Code) -> Option<&str> {
    let v = at_views::project(plan);
    let id = crate::at_bridge::at_selection_literal_string(&v.derives, &plan.code, plan.code(expr))
        .expect("K literal string");
    (id != u32::MAX).then(|| plan.str(exact_plan::StrId(id)))
}

pub fn reports(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_reports(&v.nodes, &v.events).expect("K reports")
}

pub(crate) fn native_property(plan: &exact_plan::Plan, props: &[exact_schema::PropId]) -> bool {
    let v = at_views::project(plan);
    let ids = props.iter().map(|&id| id as u32).collect::<Vec<_>>();
    crate::at_bridge::at_selection_native_property(&v.bindings, &ids).expect("K native property")
}

pub fn heading(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_heading(&v.bindings).expect("K heading")
}

pub fn test_identifiers(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_test_identifiers(&v.bindings).expect("K test identifiers")
}

pub fn autofocus(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_autofocus(&v.bindings).expect("K autofocus")
}

pub fn drag_links(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_drag_links(&v.bindings).expect("K drag links")
}

pub fn drag_assets(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_drag_assets(&v.bindings).expect("K drag assets")
}

pub fn spring_links(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_spring_links(&v.bindings).expect("K spring links")
}

pub fn hrefs(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_hrefs(&v.bindings).expect("K hrefs")
}

pub fn viewport(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_viewport(&v.bindings).expect("K viewport")
}

pub fn navigation_chrome(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_navigation_chrome(&v.bindings, &v.events, plan.router.is_some()).expect("K navigation chrome")
}

pub fn local_drops(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_local_drops(&v.bindings, &v.events).expect("K local drops")
}

pub fn keyboard_geometry(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_keyboard_geometry(&v.events).expect("K keyboard geometry")
}

pub fn native(plan: &exact_plan::Plan, kind: &str) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_native(&v.nodes, &v.bindings, &v.derives, &plan.code,
        &v.spans, &v.text, kind.as_bytes()).expect("K native view")
}

pub(crate) fn image_control_hit(plan: &exact_plan::Plan) -> bool {
    let sites = at_views::sites(plan);
    let mut scratch = vec![0; sites.len()];
    loop {
        match crate::at_bridge::at_selection_image_control_hit(&sites, &mut scratch).expect("K image hit") {
            0 => return false,
            1 => return true,
            2 => scratch.resize(scratch.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid plan ancestry"),
        }
    }
}

fn control_kind(plan: &exact_plan::Plan, n: &exact_plan::NodesRow) -> Option<exact_schema::ControlKind> {
    use exact_schema::ControlKind::*;
    let v = at_views::project(plan);
    let mut row = [0; 33];
    row[13..17].copy_from_slice(&n.bindings.start.to_le_bytes());
    row[17..21].copy_from_slice(&n.bindings.len.to_le_bytes());
    let result = crate::at_bridge::at_selection_control_kind(&row, 0, &v.bindings, &v.derives,
        &plan.code, &v.spans, &v.text).expect("K control kind");
    [Checkbox, Switch, Radio, File, Select, Range, Date, Time, DateTimeLocal, Button, Progress,
        ProgressBar].get(result as usize).copied()
}

pub fn image_roots(symbols: &str) -> Vec<&'static str> {
    let names = ["SceneImageView", "ImageLoader", "ImageDecodeScheduler", "ImageDiskCache",
        "ImagePixels", "exact_images_clock_shown_create", "exact_images_snapshot_source"];
    let mut ids = [0; 7];
    let n = crate::at_bridge::at_selection_image_roots(symbols.as_bytes(), &mut ids).expect("K image roots");
    ids[..n as usize].iter().map(|&i| names[i as usize]).collect()
}

pub(crate) fn select_control(plan: &exact_plan::Plan, canvas: bool, all_controls: bool) -> bool {
    let (rows, pool) = at_views::display(plan);
    crate::at_bridge::at_selection_select_control(&rows, &pool, canvas, all_controls).expect("K Select")
}

pub(crate) fn slider(plan: &exact_plan::Plan, canvas: bool, all_controls: bool) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_slider(&v.nodes, &v.bindings, &v.derives, &plan.code,
        &v.spans, &v.text, canvas, all_controls).expect("K slider")
}

pub(crate) fn switch_control(plan: &exact_plan::Plan, canvas: bool, all_controls: bool) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_switch_control(&v.nodes, &v.bindings, &v.derives, &plan.code,
        &v.spans, &v.text, canvas, all_controls).expect("K switch")
}

pub(crate) fn date_picker(plan: &exact_plan::Plan, canvas: bool, all_controls: bool) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_date_picker(&v.nodes, &v.bindings, &v.derives, &plan.code,
        &v.spans, &v.text, canvas, all_controls).expect("K date picker")
}

fn scan_required_links(
    plan: &exact_plan::Plan,
    origin: bool,
    needs_account: impl FnOnce() -> bool,
    each_unit: impl FnOnce(&mut dyn FnMut(exact_plan::Code)),
) -> RequiredLinks {
    let v = at_views::project(plan);
    let l = at_views::links(plan, each_unit);
    let mut answer = [0; 11];
    let scan = |reply, result: &mut [u32]| crate::at_bridge::at_selection_scan_required_links(
        &v.nodes, &v.bindings, &l.meta, &l.sources, &l.resources, &l.slots, &l.units, &v.derives,
        &plan.code, &v.spans, &v.text, origin, reply, result).expect("K links");
    let status = scan(0, &mut answer);
    if status == 1 {
        assert_eq!(scan(1 + u32::from(needs_account()), &mut answer), 0);
    } else {
        assert_eq!(status, 0);
    }
    RequiredLinks::from(answer)
}

fn required_rows(required: &RequiredLinks) -> Vec<&'static str> {
    let words = [required.requests.map_or(0, |f| 1 + u32::from(f.classifies_accounts())),
        required.transport.is_some() as u32, required.router.is_some() as u32,
        required.settings.is_some() as u32, required.lists.map_or(0, |f| 1 + u32::from(f.has_seek())),
        required.canvas.is_some() as u32, required.format.is_some() as u32,
        required.geometry.is_some() as u32, required.surface_answer.is_some() as u32,
        required.keyframes.is_some() as u32, required.components.is_some() as u32];
    let mut rows = [0; 13];
    let n = crate::at_bridge::at_selection_required_rows(&words, &mut rows).expect("K registry rows");
    static WORDS:[std::sync::OnceLock<String>;13]=[const {std::sync::OnceLock::new()};13];
    let mut ends=[0;13];
    let mut keys=[0;128];
    let ids=&rows[..n as usize];
    let used=crate::at_bridge::at_selection_link_keys(ids,&mut ends,&mut keys).unwrap();
    assert!(used as usize<=keys.len());
    let mut start=0;
    let mut result=Vec::with_capacity(ids.len());
    for (&id,&end) in ids.iter().zip(&ends) {
        let bytes=&keys[start..end as usize];
        let name=WORDS[id as usize].get_or_init(||String::from_utf8(bytes.to_vec()).unwrap());
        assert_eq!(name.as_bytes(),bytes);
        result.push(name.as_str());
        start=end as usize;
    }
    assert_eq!(start,used as usize);
    result
}

pub(crate) fn opener(entries: ClockEntries) -> &'static str {
    static OPENERS: [std::sync::OnceLock<String>;4]=[const {std::sync::OnceLock::new()};4];
    let code=crate::at_bridge::at_selection_opener(entries.wall, entries.elapsed).unwrap();
    let mut raw=[0;32];
    let n=crate::at_bridge::at_selection_opener_text(code,&mut raw).unwrap();
    assert!(n>0);
    let bytes=&raw[..n as usize];
    let text=OPENERS[code as usize].get_or_init(||String::from_utf8(bytes.to_vec()).unwrap());
    assert_eq!(text.as_bytes(),bytes);
    text
}

fn emit_registry(
    selected: &[&str],
    accessible: bool,
    registry: Registry,
    borders: bool,
) -> crate::Result<(String, String)> {
    let (kind,clock,account) = match registry {
        Registry::Ordinary => (0,0,false),
        Registry::Origin { collection, clock, account } => (1 + collection as u32, clock, account),
    };
    let mut keys = Vec::new();
    let ends = selected.iter().map(|name| {
        keys.extend_from_slice(name.as_bytes());
        u32::try_from(keys.len()).unwrap()
    }).collect::<Vec<_>>();
    let mut dst = Vec::new();
    loop {
        let n = crate::at_bridge::at_selection_emit_registry(&ends,&keys,accessible,kind,clock,
            account,borders,&mut dst).expect("K registry");
        if n < 0 {
            dst.resize((-n).try_into().unwrap(), 0);
            continue;
        }
        let header = u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
        let payload = std::str::from_utf8(&dst[4..n as usize]).unwrap();
        if header == 0 { return Err(payload.to_owned().into()); }
        let (header, swift) = payload.split_at(header);
        return Ok((header.to_owned(),swift.to_owned()));
    }
}

pub fn accessibility(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_accessibility(&v.bindings, &plan.code, &v.spans, &v.text)
        .expect("K accessibility")
}

pub fn landmarks(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_landmarks(&v.bindings, &plan.code, &v.spans, &v.text)
        .expect("K landmarks")
}

pub(crate) fn status_announcements(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_status_announcements(&v.bindings, &plan.code, &v.spans, &v.text)
        .expect("K status_announcements")
}

pub(crate) fn separator_keys(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_separator_keys(&v.nodes, &v.bindings, &v.events, &plan.code, &v.spans, &v.text)
        .expect("K separator_keys")
}

fn authored_native_hints(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_authored_native_hints(&v.bindings).expect("K authored_native_hints")
}

pub(crate) fn emits_paint(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_emits_paint(&v.bindings).expect("K emits_paint")
}

pub fn appearance(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_appearance(&v.bindings).expect("K appearance")
}

pub fn colour_scopes(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_colour_scopes(&v.bindings).expect("K colour_scopes")
}

pub fn scroll_indicators(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_scroll_indicators(&v.bindings).expect("K scroll_indicators")
}

pub fn snap(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_snap(&v.bindings).expect("K snap")
}

pub fn visual_effects(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_visual_effects(&v.bindings).expect("K visual_effects")
}

pub fn appearance_effects(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_appearance_effects(&v.bindings).expect("K appearance_effects")
}

pub fn requires_label_breaks(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_requires_label_breaks(&v.bindings).expect("K requires_label_breaks")
}

pub fn text_styles(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_text_styles(&v.nodes, &v.bindings).expect("K text_styles")
}

pub fn typography(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_typography(&v.nodes, &v.bindings).expect("K typography")
}

fn registry(
    plan: &exact_plan::Plan,
    required: &RequiredLinks,
    registry: Registry,
) -> crate::Result<((String, String), bool)> {
    let v = at_views::project(plan);
    let mode = crate::at_bridge::at_selection_registry(&v.bindings,
        matches!(registry, Registry::Origin { .. }), required.router.is_some()).expect("K registry flags");
    let rows = required_rows(required);
    Ok((emit_registry(&rows, accessibility(plan), registry, mode & 1 != 0)?, mode & 2 != 0))
}

pub(crate) fn link_border_grid(header: &mut String, swift: &mut String) {
    let mut dst = Vec::new();
    loop {
        let n = crate::at_bridge::at_selection_link_border_grid(&mut dst).expect("K border grid");
        if n < 0 {
            dst.resize((-n).try_into().unwrap(), 0);
            continue;
        }
        let split = u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
        let (c, s) = std::str::from_utf8(&dst[4..n as usize]).unwrap().split_at(split);
        header.push_str(c);
        swift.push_str(s);
        return;
    }
}

pub fn inline_paragraphs(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_inline_paragraphs(&at_views::sites(plan), &v.nodes).expect("K inline paragraphs")
}

pub(crate) fn accessibility_hidden(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_accessibility_hidden(&at_views::sites(plan), &v.nodes, &v.bindings)
        .expect("K accessibility hidden")
}

pub fn alerts(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_alerts(&v.bindings, &plan.code, &v.spans, &v.text).expect("K alerts")
}

pub(crate) fn header_search(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let sites = at_views::sites(plan);
    let mut scratch = vec![0; sites.len()];
    loop {
        match crate::at_bridge::at_selection_header_search(&sites, &v.nodes, &v.bindings, &v.derives,
            &plan.code, &v.spans, &v.text, plan.router.is_some(), &mut scratch).expect("K header search") {
            0 => return false,
            1 => return true,
            2 => scratch.resize(scratch.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid plan ancestry"),
        }
    }
}

pub(crate) fn prompt_fields(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let sites = at_views::sites(plan);
    let mut scratch = vec![0; sites.len()];
    loop {
        match crate::at_bridge::at_selection_prompt_fields(&sites, &v.nodes, &v.bindings,
            &plan.code, &v.spans, &v.text, &mut scratch).expect("K prompt fields") {
            0 => return false,
            1 => return true,
            2 => scratch.resize(scratch.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid plan ancestry"),
        }
    }
}

pub fn viewport_preferences(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let (resources, fields) = at_views::resources(plan);
    crate::at_bridge::at_selection_viewport_preferences(&resources, &fields, &v.spans, &v.text)
        .expect("K viewport preferences")
}

pub fn fold_env(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let (resources, fields) = at_views::resources(plan);
    crate::at_bridge::at_selection_fold_env(&resources, &fields, &v.spans, &v.text, &v.events, &v.bindings,
        &plan.code, plan.route_splits.len().try_into().unwrap()).expect("K fold environment")
}

pub(crate) fn style_reads(
    plan: &exact_plan::Plan,
    reads: impl Fn(u16, exact_plan::Code, &str) -> bool,
) -> bool {
    let v = at_views::project(plan);
    let mut cursor = [0; 3];
    let mut accepted=false;
    loop {
        match crate::at_bridge::at_selection_style_visit(&v.bindings,&plan.code,accepted,&mut cursor)
            .expect("K style visit") {
            0 => return false,
            1 => return true,
            2 => {
                let b=plan.bindings.get(cursor[0] as usize).unwrap();
                accepted=reads(b.id,b.expr,plan.str(exact_plan::StrId(cursor[2])));
            }
            _ => panic!("invalid style visitor cursor"),
        }
    }
}

pub(crate) fn sdui(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    crate::at_bridge::at_selection_sdui(&at_views::headers(plan), &v.bindings, &plan.code, &v.spans, &v.text)
        .expect("K SDUI")
}

pub fn clock(plan: &exact_plan::Plan) -> bool {
    let t = at_views::bytecode::Tables::new(plan);
    crate::at_bridge::at_selection_clock(&t.p, &t.text, &plan.code).expect("K wake selection")
}

pub(crate) fn swift_registry(bytes: &[u8]) -> crate::Result<((String,String),bool)> {
    let mut work=Vec::new();
    let mut packed=Vec::new();
    let mut out=[0;11];
    let mut frame=Vec::new();
    loop {
        let status=crate::at_bridge::at_selection_wire_registry(bytes,&mut work,&mut packed,&mut frame,&mut out)
            .expect("K plan and registry");
        match status {
            u32::MAX=>{
                let need=u32::try_from(out[0]).map_err(|_|"registry scratch exceeds u32")? as usize;
                let rows=u32::try_from(out[1]).map_err(|_|"span data exceeds u32")? as usize;
                assert!(need>work.len() || rows>packed.len());
                work.resize(need.max(work.len()),0);
                packed.resize(rows.max(packed.len()),0);
            }
            0xffff_fffe=>{
                let size=u32::try_from(out[0]).map_err(|_|"registry frame exceeds u32")? as usize;
                assert!(size>frame.len());
                frame.resize(size,0);
            }
            0=>{
                let header=u32::from_le_bytes(frame[..4].try_into().unwrap()) as usize;
                let body=std::str::from_utf8(&frame[4..out[0] as usize]).unwrap();
                if header==0 {return Err(body.to_owned().into());}
                let (c,swift)=body.split_at(header);
                return Ok(((c.to_owned(),swift.to_owned()),out[1]!=0));
            }
            tag=>{
                let mut text = Vec::new();
                loop {
                    let n=crate::at_bridge::at_selection_wire_diagnostic(bytes,tag,&out,&mut text)
                        .expect("K plan diagnostic");
                    assert_ne!(n,u32::MAX);
                    if n as usize<=text.len(){
                        text.truncate(n as usize);
                        return Err(String::from_utf8(text).unwrap().into())
                    }
                    text.resize(n as usize,0);
                }
            }
        }
    }
}

pub(crate) fn required_links(bytes: &[u8]) -> crate::Result<RequiredLinks> {
    let mut work=Vec::new();
    let mut packed=Vec::new();
    let mut out=[0;11];
    loop {
        let status=crate::at_bridge::at_selection_wire_links(bytes,&mut work,&mut packed,&mut out)
            .expect("K plan and links");
        match status {
            u32::MAX=>{
                let need=u32::try_from(out[0]).map_err(|_|"link scratch exceeds u32")? as usize;
                let rows=u32::try_from(out[1]).map_err(|_|"span data exceeds u32")? as usize;
                assert!(need>work.len() || rows>packed.len());
                work.resize(need.max(work.len()),0);
                packed.resize(rows.max(packed.len()),0);
            }
            0=>{
                let answer=out;
                let unit = |code| [None, Some(())][code as usize];
                return Ok(RequiredLinks {
                    requests: [None, Some(RequestFlag(false)), Some(RequestFlag(true))][answer[0] as usize],
                    transport: unit(answer[1]),
                    router: unit(answer[2]),
                    settings: unit(answer[3]),
                    lists: [None, Some(ListFlag(false)), Some(ListFlag(true))][answer[4] as usize],
                    canvas: unit(answer[5]),
                    format: unit(answer[6]),
                    geometry: unit(answer[7]),
                    surface_answer: unit(answer[8]),
                    keyframes: unit(answer[9]),
                    components: unit(answer[10]),
                });
            }
            tag=>{
                let mut text = Vec::new();
                loop {
                    let n=crate::at_bridge::at_selection_wire_diagnostic(bytes,tag,&out,&mut text)
                        .expect("K plan diagnostic");
                    assert_ne!(n,u32::MAX);
                    if n as usize<=text.len(){
                        text.truncate(n as usize);
                        return Err(String::from_utf8(text).unwrap().into())
                    }
                    text.resize(n as usize,0);
                }
            }
        }
    }
}

pub(crate) fn app_sources(bytes: &[u8]) -> crate::Result<Vec<String>> {
    let mut work=Vec::new();
    let mut out=vec![0;9];
    loop {
        let status=crate::at_bridge::at_selection_wire_sources(bytes,&mut work,&mut out)
            .expect("K plan and sources");
        match status {
            u32::MAX=>{
                let need=u32::try_from(out[0]).map_err(|_|"source scratch exceeds u32")? as usize;
                let rows=u32::try_from(out[1]).map_err(|_|"source count exceeds u32")? as usize;
                assert!(need>work.len() || rows>out.len());
                work.resize(need.max(work.len()),0);
                out.resize(rows.max(out.len()),0);
            }
            0=>return Ok(out[1..][..out[0] as usize].iter().map(|&word|{
                let at=word as u32 as usize;
                std::str::from_utf8(&bytes[at..at+(word>>32) as usize]).unwrap().to_owned()
            }).collect()),
            tag=>{
                let mut text=Vec::new();
                loop {
                    let n=crate::at_bridge::at_selection_wire_diagnostic(bytes,tag,&out,&mut text)
                        .expect("K plan diagnostic");
                    assert_ne!(n,u32::MAX);
                    if n as usize<=text.len(){
                        text.truncate(n as usize);
                        return Err(String::from_utf8(text).unwrap().into())
                    }
                    text.resize(n as usize,0);
                }
            }
        }
    }
}

pub(crate) fn press_haptics(plan: &exact_plan::Plan) -> bool {
    let mut t = at_views::bytecode::Tables::new(plan);
    let v = at_views::project(plan);
    let mut work = vec![0; t.p.len() + plan.code.len()];
    loop {
        let mut values = vec![0; work.len() * 2 + 8];
        match crate::at_bridge::at_selection_press_haptics(&v.nodes, &v.bindings, &v.derives, &plan.code,
            &v.spans, &v.text, &t.text, &mut t.p, &mut work, &mut values).expect("K press haptics") {
            0 => return false,
            1 => return true,
            2 => work.resize(work.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid press query status"),
        }
    }
}

pub(crate) fn kind_refusals(plan: &exact_plan::Plan, draws: bool) -> Vec<KindRefusal> {
    let v = at_views::project(plan);
    let mut kinds = vec![0; plan.nodes.len()];
    let mut out = Vec::new();
    loop {
        let n = crate::at_bridge::at_selection_kind_refusals(&v.nodes, &v.bindings, &v.derives,
            &plan.code, &v.spans, &v.text, draws, &mut kinds, &mut out).expect("K kind refusals");
        if n < 0 {
            assert_ne!(n, -1, "short kind projection");
            out.resize((-n).try_into().unwrap(), 0);
            continue;
        }
        let mut rows = Vec::new();
        let mut rest = &out[..n as usize];
        while !rest.is_empty() {
            let mut field = || {
                let end = rest.iter().position(|&b| b == 0).unwrap();
                let value = std::str::from_utf8(&rest[..end]).unwrap().to_owned();
                rest = &rest[end+1..];
                value
            };
            let (key, description, guidance) = (field(), field(), field());
            let count = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            let (ids, tail) = rest[4..].split_at(count * 4);
            let nodes = ids.chunks_exact(4).map(|id|
                exact_plan::NodesId(u32::from_le_bytes(id.try_into().unwrap()))).collect();
            rows.push(KindRefusal { key, description, guidance, nodes });
            rest = tail;
        }
        return rows;
    }
}

pub fn pinned_headers(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let sites = at_views::sites(plan);
    let mut scratch = vec![0u32; sites.len() + 15 * plan.bindings.len()];
    match crate::at_bridge::at_selection_pinned_headers(&sites, &v.nodes, &v.bindings, &v.derives,
            &plan.code, &v.spans, &v.text, &mut scratch).unwrap() {
        0 => false,
        1 => true,
        other => panic!("pinned header projection failed with {other}"),
    }
}

pub fn vector_sites(plan: &exact_plan::Plan) -> std::collections::BTreeSet<u32> {
    let sites = at_views::sites(plan);
    let roots = svg_roots(plan);
    let (parents, boundaries) = at_views::vector_edges(plan);
    let mut walked = vec![0; parents.len()];
    let mut marked = vec![0; parents.len()];
    let mut stack = vec![0; sites.len()];
    loop {
        match crate::at_bridge::at_selection_vector_sites(&sites, &roots, &parents, &boundaries,
                &mut stack, &mut walked, &mut marked).expect("K vector sites") {
            0 => return marked.iter().enumerate().filter_map(|(i, &m)| (m != 0).then_some(i as u32)).collect(),
            2 => stack.resize(stack.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid vector inputs"),
        }
    }
}

pub fn tier2_text_promotions(plan: &exact_plan::Plan) -> Vec<exact_core_plan::Tier2Promotion> {
    let skip: Vec<_> = vector_sites(plan).into_iter().collect();
    let (mut rows, bytes) = at_views::display(plan);
    let mut out = vec![0; rows.len()];
    let n = crate::at_bridge::at_selection_tier2_text_promotions(&skip, &bytes, &mut rows, &mut out)
        .expect("K text promotions");
    let word = |id: u32| -> &'static str {
        static WORDS: [std::sync::OnceLock<String>; 512] = [const { std::sync::OnceLock::new() }; 512];
        WORDS[id as usize].get_or_init(|| {
            let mut text = vec![0; 128];
            let end = crate::at_bridge::cp_display_dictionary(id, &mut text).expect("K promotion name");
            String::from_utf8(text[..end as usize].to_vec()).unwrap()
        })
    };
    out[..n as usize].chunks_exact(3).map(|r| exact_core_plan::Tier2Promotion {
        node: r[0], property: word(r[1]), reason: word(r[2]),
    }).collect()
}

pub fn needs_tier2_text(plan: &exact_plan::Plan) -> bool {
    let skip: Vec<_> = vector_sites(plan).into_iter().collect();
    let (mut rows, bytes) = at_views::display(plan);
    let mut out = vec![0; rows.len()];
    match crate::at_bridge::at_selection_needs_tier2_text(&skip, &bytes, &mut rows, &mut out)
        .expect("K text promotion flag") {
        0 => false,
        1 => true,
        _ => panic!("invalid text promotion projection"),
    }
}

pub(crate) fn uses_box_transforms(plan: &exact_plan::Plan) -> bool {
    let v = at_views::project(plan);
    let fields: Vec<_> = plan.types.iter().map(|t| t.fields.len).collect();
    let skip: Vec<_> = vector_sites(plan).into_iter().collect();
    let mut code = vec![0; 4 * plan.code.len()];
    let mut stack = vec![0; plan.code.len()];
    match crate::at_bridge::at_selection_uses_box_transforms(&v.nodes, &v.bindings, &v.events,
            &plan.code, &v.spans, &v.text, &fields, &skip, &mut code, &mut stack).expect("K box transforms") {
        0 => false,
        1 => true,
        _ => panic!("insufficient transform scratch"),
    }
}

fn gesture_carried_style(id: u32) -> bool {
    crate::at_bridge::at_selection_gesture_carried_style(id).expect("K carried style")
}

pub fn native_hints(plan: &exact_plan::Plan) -> bool {
    let v=at_views::project(plan);
    let tabs:Vec<_>=plan.routes.iter().map(|r|u8::from(r.tab)).collect();
    crate::at_bridge::at_selection_native_hints(&v.nodes,&v.bindings,&plan.code,&v.spans,&v.text,
        &tabs,foreground_blur(plan),press_haptics(plan)).unwrap()
}

pub(crate) fn swift_origin_registry(envelope: &[u8]) -> crate::Result<((String,String),bool)> {
    let mut packed=Vec::new();
    let mut normalized=Vec::new();
    let mut scratch=Vec::new();
    let mut map=Vec::new();
    let mut message=Vec::new();
    let mut out=[0u64;2];
    loop {
        match crate::at_bridge::at_selection_wire_origin_registry(&mut packed,envelope,&mut normalized,&mut scratch,
                                                         &mut map,&mut message,&mut out).unwrap() {
            0=>{
                let header=u32::from_le_bytes(message[..4].try_into().unwrap()) as usize;
                let frame=std::str::from_utf8(&message[4..out[0] as usize]).unwrap();
                let (c,swift)=frame.split_at(header);
                return Ok(((c.to_owned(),swift.to_owned()),out[1]!=0));
            }
            1=>return Err(String::from_utf8(message[..out[0] as usize].to_vec()).unwrap().into()),
            u32::MAX=>{
                let size=usize::try_from(out[1]).unwrap();
                match out[0] {
                    0 if size>normalized.len()=>normalized.resize(size,0),
                    1 if size>scratch.len()=>scratch.resize(size,0),
                    2 if size>map.len()=>map.resize(size,0),
                    3 if size>message.len()=>message.resize(size,0),
                    4 if size>packed.len()=>packed.resize(size,0),
                    _=>panic!("invalid collection request {out:?}")
                }
            }
            status=>panic!("collection ABI {status}")
        }
    }
}
