extern crate event_bindings as k;
use std::sync::OnceLock;
#[path = "reach.rs"]
pub(crate) mod reach;

fn spelling(kind: u32, window: bool) -> &'static str {
    static NAMES: [OnceLock<String>; 184] = [const { OnceLock::new() }; 184];
    NAMES[2 * kind as usize + window as usize]
        .get_or_init(|| k::text(|dst| k::web_events_text(kind, window as u32, dst)))
}
pub(crate) fn disposition(kind: EventKind) -> Disposition {
    match admitted(kind, true) {
        Ok(row) => Disposition::Lowered(row),
        Err(s) => Disposition::Refused(s),
    }
}
fn admitted(kind: EventKind, window: bool) -> Result<Lowered, &'static str> {
    let row = k::web_events_row(kind as u32, window as u32).unwrap();
    let dom = spelling(kind as u32, window);
    if row.dom == 0 {
        return Err(dom);
    }
    Ok(Lowered {
        dom,
        inline: row.inline_code != 0,
        carried: CARRIED[row.carried as usize],
        attachment: ATTACHMENTS[row.attachment as usize],
    })
}
pub(crate) fn admit(kind: EventKind) -> Result<Lowered, String> {
    admit_for(kind, false)
}
pub(crate) fn admit_for(kind: EventKind, window: bool) -> Result<Lowered, String> {
    admitted(kind, window).map_err(str::to_owned)
}
pub(crate) fn on_control(mut row: Lowered, kind: &str) -> Lowered {
    row.carried =
        CARRIED[k::web_events_control(row.carried as u32, kind.as_bytes()).unwrap() as usize];
    row
}
pub(crate) fn extended(kind: EventKind) -> bool {
    k::web_events_extended(kind as u32).unwrap()
}
fn hook_result(result: Result<Vec<u8>, i64>, anchor: &str) -> Result<String, String> {
    result
        .map(|v| String::from_utf8(v).unwrap())
        .map_err(|code| {
            assert_eq!(code, -4);
            k::text(|dst| k::web_events_hook_error(anchor.as_bytes(), dst))
        })
}
pub(crate) fn replace_once(
    source: &str,
    anchor: &str,
    replacement: &str,
) -> Result<String, String> {
    hook_result(
        k::bytes(|dst| {
            k::web_events_replace(
                source.as_bytes(),
                anchor.as_bytes(),
                replacement.as_bytes(),
                dst,
            )
        }),
        anchor,
    )
}
const AUDIT: u32 = option_env!("EXACT_CONTROL_AUDIT").is_some() as u32;
pub(crate) fn arguments(
    row: Lowered,
    count: usize,
    window: bool,
) -> Result<Vec<&'static str>, String> {
    static SPELLINGS: [OnceLock<String>; 300] = [const { OnceLock::new() }; 300];
    let arg = |i, dst: &mut [u8]| {
        k::web_events_argument(
            row.carried as u32,
            count.try_into().unwrap_or(u32::MAX),
            i,
            window as u32,
            AUDIT,
            dst,
        )
    };
    if arg(0, &mut []).unwrap() == -3 {
        return Err(k::text(k::web_events_arity_error));
    }
    Ok((0..count)
        .map(|i| {
            SPELLINGS[(row.carried as usize * 2 + window as usize) * 6 + i]
                .get_or_init(|| k::text(|dst| arg(i as u32, dst)))
                .as_str()
        })
        .collect())
}
pub(crate) fn event_field(kind: EventKind) -> String {
    k::text(|dst| k::web_events_field(kind as u32, dst))
}
fn codes(events: impl IntoIterator<Item = EventKind>) -> Vec<u8> {
    events.into_iter().map(|x| x as u8).collect()
}
pub(crate) fn form(p: &Plan, n: &exact_plan::NodesRow) -> bool {
    k::web_events_form(
        (n.node_type == exact_kernel_style::NodeType::TextInput as u8) as u32,
        &codes(n.handlers.iter().map(|h| p.handler(h).event)),
    )
    .unwrap()
}
pub(crate) fn multiple(p: &Plan) -> bool {
    k::web_events_multiple(&p.nodes.iter().map(|n| n.handlers.len).collect::<Vec<_>>()).unwrap()
}
pub(crate) fn extended_events(
    nodes: impl Iterator<Item = exact_plan::NodesRow>,
    events: impl Iterator<Item = EventKind>,
) -> bool {
    k::web_events_extended_events(
        &nodes.map(|n| n.handlers.len).collect::<Vec<_>>(),
        &codes(events),
    )
    .unwrap()
}
pub(crate) fn kinds(p: &Plan) -> Vec<EventKind> {
    let list = codes(p.handlers.iter().map(|h| h.event));
    let mut dst = vec![0; list.len()];
    assert_eq!(
        k::web_events_kinds(&list, &mut dst).unwrap(),
        list.len() as i64
    );
    dst.into_iter()
        .map(|x| EventKind::from_wire(x).unwrap())
        .collect()
}
pub(crate) fn binding_declares_gesture(p: &Plan, code: exact_plan::Code) -> bool {
    exact_plan::bytecode::instructions(p.code(code))
        .flatten()
        .filter(|i| k::web_events_gesture_request(0, i.op as u32).unwrap())
        .any(|i| {
            k::web_events_declares(p.str(exact_plan::StrId(i.args[0] as u32)).as_bytes()).unwrap()
        })
}
pub(crate) fn node_has_gesture(p: &Plan, site: usize) -> bool {
    p.node(exact_plan::NodesId(site as u32))
        .bindings
        .iter()
        .any(|i| {
            let b = p.binding(i);
            let dataset =
                k::web_events_gesture_request(1, ((b.kind as u32) << 16) | u32::from(b.id))
                    .unwrap();
            k::web_events_gesture(
                dataset as u32,
                (dataset && binding_declares_gesture(p, b.expr)) as u32,
            )
            .unwrap()
        })
}
pub(crate) fn layout_pan(p: &Plan) -> bool {
    let list = codes(p.handlers.iter().map(|h| h.event));
    match k::web_events_pan_request(&list).unwrap() {
        0 => false,
        1 => true,
        _ => p.nodes.iter().enumerate().any(|(i, n)| {
            let local = codes(n.handlers.iter().map(|h| p.handler(h).event));
            let mut request = k::web_events_pan_site(&local, 0).unwrap();
            if request == 2 {
                request =
                    k::web_events_pan_site(&local, 1 + node_has_gesture(p, i) as u32).unwrap();
            }
            request == 1
        }),
    }
}
pub(crate) fn keyboard(e: EventKind) -> bool {
    k::web_events_keyboard(e as u32).unwrap()
}
pub(crate) fn menu_record(p: &Plan, h: &exact_plan::HandlersRow) -> bool {
    k::web_events_menu(h.event as u32, p.action(h.action).params.len, h.args.len).unwrap()
}
pub(crate) fn key_record(p: &Plan, h: &exact_plan::HandlersRow) -> bool {
    k::web_events_key(h.event as u32, p.action(h.action).params.len, h.args.len).unwrap()
}
pub(crate) fn hover(p: &Plan) -> bool {
    k::web_events_hover(&codes(p.handlers.iter().map(|h| h.event))).unwrap()
}
pub(crate) fn focused_blur(p: &Plan) -> String {
    k::text(|dst| k::web_events_blur(multiple(p) as u32, dst))
}
use crate::control_emission::RowHooks;
fn flags(multi: bool, input: bool, owned: bool, routed: bool, h: &RowHooks) -> u32 {
    k::flags(&[
        multi,
        input,
        owned,
        routed,
        h.retired_events,
        h.menu_pointer,
        h.layout_pan,
        h.retain_events,
        h.control_dispatch == Some(false),
        h.control_dispatch == Some(true),
        h.window_scroll,
        h.unbound_multi_input,
        h.settle_cancelled_input,
        h.text_input,
        h.ordered,
        h.route_blur,
        h.native_views,
        AUDIT != 0,
    ])
}
fn runtime_for(
    ks: &[EventKind],
    multi: bool,
    input: bool,
    owned: bool,
    routed: bool,
    h: &RowHooks,
) -> String {
    let kinds = codes(ks.iter().copied());
    let request = k::web_events_edge(&kinds).unwrap();
    let edge = if request & 1 != 0 {
        reach::runtime(
            h.window_reach,
            h.contained_reach,
            h.retired_events,
            h.window_measured_reach,
            request & 2 != 0,
            h.window_margin.0,
            h.window_margin.1,
        )
    } else {
        String::new()
    };
    k::text(|dst| {
        k::web_events_runtime(
            &kinds,
            flags(multi, input, owned, routed, h),
            edge.as_bytes(),
            dst,
        )
    })
}
pub(crate) fn direct_form_runtime() -> String {
    runtime_for(
        &[EventKind::Submit],
        false,
        false,
        false,
        false,
        &RowHooks::default(),
    )
}
pub(crate) fn runtime(p: &Plan, input: bool) -> String {
    runtime_for(
        &kinds(p),
        multiple(p),
        input,
        false,
        false,
        &RowHooks {
            retired_events: hover(p),
            layout_pan: layout_pan(p),
            menu_pointer: p.handlers.iter().any(|h| menu_record(p, &h)),
            settle_cancelled_input: p.router.is_none(),
            route_blur: p.router.is_some(),
            ..Default::default()
        },
    )
}
pub(crate) fn patch(mode: u32, a: u32, b: u32, c: u32, source: &str) -> Result<String, String> {
    let result = k::bytes(|dst| {
        let size = dst.len().max(source.len());
        k::web_events_patch(
            mode,
            a,
            b,
            c,
            source.as_bytes(),
            &mut vec![0; size],
            &mut vec![0; size],
            dst,
        )
    });
    result
        .map(|bytes| String::from_utf8(bytes).unwrap())
        .map_err(|status| {
            let step = u32::try_from(-10 - status).unwrap();
            let anchor = k::text(|dst| k::web_events_anchor(mode, step, dst));
            k::text(|dst| k::web_events_hook_error(anchor.as_bytes(), dst))
        })
}
pub(crate) fn retirement_turn(
    src: String,
    hover: bool,
    blur: bool,
    dialog: bool,
) -> Result<String, String> {
    patch(0, hover as u32, blur as u32, dialog as u32, &src)
}
pub(crate) fn wire(p: &Plan, src: &str, anchor: &str) -> Result<String, String> {
    let helper = runtime(p, true);
    let attached =
        k::text(|dst| k::web_events_click(&[], multiple(p) as u32, anchor.as_bytes(), 0, dst));
    hook_result(
        k::bytes(|dst| {
            k::web_events_wire(
                helper.as_bytes(),
                src.as_bytes(),
                anchor.as_bytes(),
                attached.as_bytes(),
                dst,
            )
        }),
        anchor,
    )
}
pub(crate) fn row_wire(
    ks: &[EventKind],
    cold: bool,
    multi: bool,
    _input: bool,
    h: &RowHooks,
    inert: &str,
    routed: bool,
) -> Result<(String, String), String> {
    let kinds = codes(ks.iter().copied());
    let click = k::text(|dst| {
        k::web_events_click(
            &kinds,
            flags(multi, false, cold, routed, h),
            h.click.as_bytes(),
            1,
            dst,
        )
    });
    Ok((
        runtime_for(ks, multi, false, cold, routed, h),
        h.runtime("", &click, inert)?,
    ))
}
