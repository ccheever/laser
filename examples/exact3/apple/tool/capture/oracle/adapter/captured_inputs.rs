use crate::capture_bridge as k;

impl CapturedInputs {
    pub fn for_plan(
        p: &exact_plan::Plan,
        clock: bool,
        scroll: bool,
        companion: bool,
        dialogs: bool,
    ) -> Option<Self> {
        let v = k::views::project(p);
        let flags = k::bits(&[
            clock,
            scroll,
            companion,
            dialogs,
            super::sharing::uses_share(p),
        ]) | (k::bits(&[
            exact_core_link::plan_uses_native_views(p),
            exact_core_link::plan_uses_refresh(p),
        ]) << 12);
        let row = k::at_capture_plan_inputs(
            flags,
            &v.nodes,
            &v.bindings,
            &v.events,
            &v.derives,
            &p.code,
            &v.spans,
            &v.text,
        )
        .unwrap();
        (row & 1 != 0).then_some(Self {
            clock: row & 2 != 0,
            shown: row & 4 != 0,
        })
    }
    pub fn emit_worlds(self, h: &mut String, s: &mut String) {
        k::pair(4, 0, "", h, s)
    }
    pub fn emit_identifiers(self, h: &mut String, s: &mut String, worker: bool) {
        k::pair(5, worker as u32, "", h, s)
    }
    pub fn emit(self, h: &mut String, s: &mut String, l: LinkSelection) {
        let f = k::bits(&[
            l.native,
            l.reports,
            l.development,
            l.inspect,
            l.companion,
            l.accessible,
            l.navigation,
            l.core_in_app,
            l.styled,
            l.worker,
            self.clock,
            self.shown,
        ]);
        k::pair(3, f, "", h, s)
    }
}

impl DialogEntries {
    pub fn for_plan(
        p: &exact_plan::Plan,
        canvas: bool,
        resident: bool,
        companion: bool,
    ) -> Option<Self> {
        let row = k::at_capture_dialogs(
            canvas,
            resident,
            companion,
            exact_core_plan::dialog_commands_required(p),
            exact_core_plan::back_guards_required(p),
        )
        .unwrap();
        (row & 1 != 0).then_some(Self {
            prefix: ["exact_clock_shown_", "exact_images_clock_shown_"][((row >> 3) & 1) as usize],
            commands: row & 2 != 0,
            guards: row & 4 != 0,
            resident: row & 16 != 0,
        })
    }
    pub fn emit(self, c: &mut String, h: &mut String, s: &mut String) {
        let f = k::bits(&[
            true,
            self.commands,
            self.guards,
            self.prefix == "exact_images_clock_shown_",
            self.resident,
        ]);
        c.push_str(&k::render(7, f, 2, ""));
        k::pair(7, f, "", h, s)
    }
}

pub(super) fn add_event_sources(
    sources: &mut Vec<PathBuf>,
    p: &exact_plan::Plan,
    fields: bool,
    all_events: bool,
    other_native: bool,
) {
    let v = k::views::project(p);
    let mask = k::at_capture_events(&v.nodes, &v.events, fields, all_events, other_native).unwrap();
    k::paths(sources, k::render(8, mask, 0, ""))
}

impl super::swift_hooks::SwiftHooks {
    pub(crate) fn select_header_search(&mut self, search: bool, sources: &mut Vec<PathBuf>) {
        let f = k::bits(&[
            self.owner.inspector,
            self.window_host,
            search,
            self.field,
            self.worker_engine,
            self.canvas,
            self.owner.search_detail,
        ]);
        let mask = k::at_capture_search(f).unwrap();
        self.header_search = mask & 2 != 0;
        k::paths(sources, k::render(9, mask, 0, ""))
    }
}

pub(super) fn no_header_search(s: &mut String) {
    s.push_str(&k::render(11, 0, 0, ""))
}
pub(super) fn add_editor_sources(
    sources: &mut Vec<PathBuf>,
    keyboard: bool,
    insets: bool,
    textarea: bool,
) {
    k::paths(
        sources,
        k::render(10, k::bits(&[keyboard, insets, textarea]), 0, ""),
    )
}
pub(super) fn emit_field_entries(
    sources: &mut Vec<PathBuf>,
    h: &mut String,
    s: &mut String,
    row: FieldEntries,
) {
    let f = k::bits(&[
        row.origin.is_some(),
        row.canvas,
        row.selected.is_some(),
        row.companion,
        row.submit,
        row.completion,
        row.commands,
        row.autofocus,
        row.image_queue_probe,
        row.secure,
        row.shown,
        row.selected.is_some_and(|r| r.clock),
    ]);
    let prefix = row.origin.unwrap_or("");
    k::paths(sources, k::render(6, f, 2, prefix));
    k::pair(6, f, prefix, h, s);
    match k::at_capture_field_failure(f).unwrap() {
        0 => (),
        1 => panic!("a UIKit field selects the shown-input session"),
        2 => panic!("assertion failed: companion && !canvas"),
        3 => panic!("assertion failed: shown"),
        _ => unreachable!(),
    }
}
pub(super) fn emit_installers(
    h: &mut String,
    s: &mut String,
    canvas: bool,
    resident: bool,
    selected: [bool; 5],
) {
    k::pair(
        12,
        k::bits(&selected) | (k::bits(&[canvas, resident]) << 5),
        "",
        h,
        s,
    )
}
pub(super) fn check_clock(
    clock: bool,
    capture: Option<CapturedInputs>,
    archive: &str,
    args: &[String],
) -> crate::Result<()> {
    let row = capture.map_or(0, |r| k::bits(&[true, r.clock, r.shown]));
    let state = args
        .iter()
        .fold(0, |n, arg| k::at_capture_define(n, arg.as_bytes()).unwrap());
    if k::at_capture_clock(clock, row, state, archive.as_bytes()).unwrap() {
        Ok(())
    } else {
        Err(k::render(13, 0, 0, archive).into())
    }
}
