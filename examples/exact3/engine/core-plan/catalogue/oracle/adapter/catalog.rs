use crate::k;
use exact_plan::Plan;
include!(concat!(env!("OUT_DIR"), "/constants.rs"));
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AdmissionHost {
    Portable,
    UIKit,
    AppKit,
    AndroidCanvas,
}
impl AdmissionHost {
    pub(crate) fn uikit_viewport(self, c: Option<crate::StyleColumn>) -> bool {
        k::cp_catalogue_uikit_viewport(self as u32, c.map_or(u32::MAX, |v| v as u32)).unwrap()
    }
}
pub fn name(rows: &[(u16, &'static str)], id: u16) -> Option<&'static str> {
    let ids: Vec<u32> = rows.iter().map(|r| u32::from(r.0)).collect();
    rows.get(k::cp_name(&ids, id.into()).unwrap() as usize)
        .map(|r| r.1)
}
pub(super) fn qualified(prefix: &str, value: &str) -> String {
    let mut buffer = vec![0; prefix.len() + value.len()];
    let n = k::cp_catalogue_qualified(prefix.as_bytes(), value.as_bytes(), &mut buffer).unwrap();
    assert_eq!(n, buffer.len() as i64);
    String::from_utf8(buffer).unwrap()
}
pub fn section_counts(p: &Plan) -> [(&'static str, usize); 63] {
    let lengths = [SECTION_LENGTHS].map(|n| u32::try_from(n).unwrap());
    let mut counts = [0; 63];
    assert_eq!(k::cp_section_counts(&lengths, &mut counts).unwrap(), 0);
    std::array::from_fn(|i| (SECTIONS[i], counts[i] as usize))
}
fn drain(mut mask: u64, mut emit: impl FnMut(usize)) {
    assert_ne!(mask, u64::MAX);
    while mask != 0 {
        emit(mask.trailing_zeros() as usize);
        mask &= mask - 1;
    }
}
pub fn header(p: &Plan, visit: &mut dyn FnMut(&str)) {
    let fields = [
        p.app_id.len() as u32,
        p.router.is_some() as u32,
        p.locale.is_some() as u32,
        p.format.is_some() as u32,
        p.snapshot_entry.len() as u32,
        p.surface.len() as u32,
        p.snapshot_refresh.is_some() as u32,
    ];
    drain(k::cp_header(&fields).unwrap().into(), |i| visit(HEADERS[i]))
}
pub fn features(p: &Plan, visit: &mut dyn FnMut(&str, &str)) {
    let mut row = |table, fields: &[u32], method: &str, body: &str, values: &[(usize, &str)]| {
        let mask = k::cp_features(table, fields, method.as_bytes(), body.as_bytes()).unwrap();
        drain(mask, |i| {
            visit(
                FEATURES[i],
                values.iter().find(|r| r.0 == i).map_or("", |r| r.1),
            )
        });
    };
    for r in &p.types {
        row(0, &[r.kind as u32], "", "", &[(0, r.kind.name())])
    }
    for r in &p.slots {
        row(
            6,
            &[
                r.init.len,
                r.owner.is_some() as u32,
                r.late as u32,
                r.persist as u32,
            ],
            "",
            "",
            &[],
        )
    }
    for r in &p.resources {
        row(
            8,
            &[
                r.args.len,
                r.context.into(),
                r.initial.len,
                r.initial_args.len,
                r.reader as u32,
                r.placeholder.is_some() as u32,
                r.placeholder_value.len,
                r.each.len,
                r.transient as u32,
                r.keep as u32,
                r.gate.len,
            ],
            "",
            "",
            &[],
        )
    }
    for r in &p.mutations {
        row(
            9,
            &[r.refreshes.len, r.then.is_some() as u32, r.mode as u32],
            "",
            "",
            &[(18, r.mode.name())],
        )
    }
    for r in &p.fetches {
        row(
            15,
            &[r.params.len, r.headers.len, p.str(r.pointer).len() as u32],
            p.str(r.method),
            p.str(r.body),
            &[],
        )
    }
    for r in &p.timers {
        let mut bytes = [0; 3];
        let n = k::cp_catalogue_wait(r.wait.into(), &mut bytes).unwrap() as usize;
        row(
            22,
            &[
                r.change as u32,
                r.wait.into(),
                r.max_ms,
                r.tolerance_ms,
                r.interval_ms,
                r.once as u32,
                r.frame as u32,
                r.gated as u32,
                r.keyed as u32,
            ],
            "",
            "",
            &[(26, std::str::from_utf8(&bytes[..n]).unwrap())],
        )
    }
    for r in &p.sequences {
        row(
            23,
            &[
                r.gated as u32,
                r.keyed as u32,
                r.tracks.len,
                r.bpm.len,
                r.from.len,
                r.count_in.len,
                r.clock.len,
                r.clock_out.len,
                r.ended.is_some() as u32,
            ],
            "",
            "",
            &[],
        )
    }
    for r in &p.regions {
        row(24, &[r.kind as u32], "", "", &[(47, r.kind.name())])
    }
    for r in &p.surfaces {
        row(27, &[r.mode as u32], "", "", &[(48, r.mode.name())])
    }
    for r in &p.handlers {
        row(32, &[r.event as u32], "", "", &[(49, r.event.name())])
    }
    for r in &p.routes {
        row(
            33,
            &[
                r.parent.is_some() as u32,
                r.tab as u32,
                r.notfound as u32,
                r.render as u32,
                r.activate as u32,
                r.paint as u32,
                p.str(r.pages).len() as u32,
                r.pages_args.len,
                r.presentation as u32,
            ],
            "",
            "",
            &[
                (53, r.render.name()),
                (54, r.activate.name()),
                (55, r.paint.name()),
                (58, r.presentation.name()),
            ],
        )
    }
    for r in &p.route_params {
        row(49, &[r.kind as u32], "", "", &[(59, r.kind.name())])
    }
}
pub fn module_features(p: &Plan, r: &exact_plan::ModulesRow, visit: &mut dyn FnMut(&str, &str)) {
    let fields = [
        r.send as u32,
        r.live as u32,
        p.str(r.request).len() as u32,
        p.str(r.sync).len() as u32,
        p.str(r.substitute).len() as u32,
    ];
    drain(k::cp_module_features(&fields).unwrap().into(), |i| {
        visit(FEATURES[60 + i], "")
    })
}
