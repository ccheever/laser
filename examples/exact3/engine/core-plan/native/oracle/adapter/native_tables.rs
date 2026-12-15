use crate::{native_abi as k, AdmissionHost, StyleColumn};
#[cfg(not(exact_core_no_std))]
use alloc::format;
use alloc::vec::Vec;
use exact_plan::{BindingsId, BindingsRow, NodesRow, Plan};
include!("dispatch.rs");

pub fn appkit_settings_shortcut(s: &str) -> bool {
    k::cp_native_tables_appkit_settings_shortcut(s.as_bytes()).unwrap()
}
pub fn appkit_window_name(s: &str) -> bool {
    k::cp_native_tables_appkit_window_name(s.as_bytes()).unwrap()
}
pub fn is_alertdialog_role(s: &str) -> bool {
    k::cp_native_tables_is_alertdialog_role(s.as_bytes()).unwrap()
}
pub fn is_popover_command(s: &str) -> bool {
    k::cp_native_tables_is_popover_command(s.as_bytes()).unwrap()
}
pub fn is_popover_hide_action(s: &str) -> bool {
    k::cp_native_tables_is_popover_hide_action(s.as_bytes()).unwrap()
}
pub fn uikit_refuses_popover_root(a: bool, b: bool) -> bool {
    k::cp_native_tables_uikit_refuses_popover_root(a, b).unwrap()
}
pub fn uikit_admits_popover_close(a: bool, b: bool, c: bool) -> bool {
    k::cp_native_tables_uikit_admits_popover_close(a, b, c).unwrap()
}
pub fn literal_viewport_cover(p: &Plan, b: &BindingsRow) -> bool {
    let value = crate::literal_value(p, b);
    let s = value.as_ref().and_then(|v| v.as_str()).unwrap_or_default();
    k::cp_native_tables_literal_viewport_cover(b.kind as u32, b.id.into(), s.as_bytes()).unwrap()
}
pub(crate) fn uikit_scene(host: AdmissionHost, column: Option<StyleColumn>) -> bool {
    k::cp_native_tables_uikit_scene(
        host as u32,
        column == Some(StyleColumn::Ios),
        cfg!(exact_native),
    )
    .unwrap()
}
fn events(p: &Plan) -> Vec<u8> {
    p.handlers.iter().map(|h| h.event as u8).collect()
}
pub(crate) fn handlers(p: &Plan) -> u8 {
    k::cp_native_tables_handlers(
        &events(p),
        crate::uses_selection_group(p),
        cfg!(not(exact_core_no_std)),
    )
    .unwrap() as u8
}
pub(crate) fn packed(b: &BindingsRow) -> u32 {
    ((b.kind as u32) << 16) | u32::from(b.id)
}
fn bindings(p: &Plan) -> Vec<u32> {
    p.bindings.iter().map(|b| packed(&b)).collect()
}
pub fn selection(p: &Plan) -> u8 {
    k::cp_native_tables_selection(
        &bindings(p),
        &events(p),
        crate::uses_selection_group(p),
        cfg!(exact_scene_admission),
        cfg!(not(exact_core_no_std)),
        cfg!(exact_native),
    )
    .unwrap() as u8
}
pub fn selection_for_native(p: &Plan, scene: bool) -> u8 {
    k::cp_native_tables_selection_for_native(
        &bindings(p),
        &events(p),
        crate::uses_selection_group(p),
        scene,
        cfg!(not(exact_core_no_std)),
    )
    .unwrap() as u8
}
#[cfg(exact_native)]
#[path = "mounted.rs"]
mod mounted;
#[cfg(exact_native)]
pub use mounted::CommandTargets;
#[cfg(exact_native)]
pub(crate) fn binding(b: &BindingsRow) -> u8 {
    k::cp_native_tables_binding(
        b.kind as u32,
        b.id.into(),
        cfg!(exact_scene_admission),
        cfg!(not(exact_core_no_std)),
    )
    .unwrap() as u8
}
#[derive(Clone, Copy)]
pub struct NativeTables {
    mask: u8,
    pub(crate) host: AdmissionHost,
    #[cfg(exact_native)]
    check: Option<fn(&Plan, bool, &mut crate::Admission)>,
    #[cfg(exact_native)]
    pub field: Option<mounted::Field>,
    #[cfg(exact_native)]
    pub viewport: Option<mounted::Reader>,
    #[cfg(all(exact_native, exact_scene_admission))]
    pub title: Option<mounted::Reader>,
    #[cfg(exact_native)]
    pub effect: Option<mounted::Effect>,
    #[cfg(exact_native)]
    pub dialog: Option<mounted::Dialog>,
    #[cfg(exact_native)]
    pub dialog_part: Option<mounted::Part>,
    #[cfg(exact_native)]
    pub snap: Option<mounted::Snap>,
    #[cfg(exact_native)]
    pub presentation: Option<fn(&Plan) -> crate::presentation::Policies>,
}
impl NativeTables {
    #[cfg(not(exact_native))]
    pub const UIKIT_TEST: Self = Self {
        mask: MASKS[255],
        host: AdmissionHost::UIKit,
    };
    pub const fn select<const MASK: u8>() -> Self {
        Self {
            mask: MASKS[MASK as usize],
            host: AdmissionHost::CURRENT,
            #[cfg(exact_native)]
            check: if mounted::available(MASK, 0) {
                Some(mounted::check::<MASK>)
            } else {
                None
            },
            #[cfg(exact_native)]
            field: if mounted::available(MASK, 1) {
                Some(mounted::field)
            } else {
                None
            },
            #[cfg(exact_native)]
            viewport: if mounted::available(MASK, 2) {
                Some(mounted::viewport)
            } else {
                None
            },
            #[cfg(all(exact_native, exact_scene_admission))]
            title: if mounted::available(MASK, 3) {
                Some(mounted::title)
            } else {
                None
            },
            #[cfg(exact_native)]
            effect: if mounted::available(MASK, 4) {
                Some(mounted::effect)
            } else {
                None
            },
            #[cfg(exact_native)]
            dialog: if mounted::available(MASK, 5) {
                Some(mounted::dialog)
            } else {
                None
            },
            #[cfg(exact_native)]
            dialog_part: if mounted::available(MASK, 6) {
                Some(mounted::part)
            } else {
                None
            },
            #[cfg(exact_native)]
            snap: if mounted::available(MASK, 7) {
                Some(mounted::snap)
            } else {
                None
            },
            #[cfg(exact_native)]
            presentation: if mounted::available(MASK, 8) {
                Some(crate::presentation::resolve)
            } else {
                None
            },
        }
    }
    #[cfg(exact_native)]
    pub(crate) fn admit(self, p: &Plan, ios: bool, a: &mut crate::Admission) {
        if let Some(check) = self.check {
            check(p, ios, a);
        }
    }
    pub const fn mask(self) -> u8 {
        self.mask
    }
}
#[cfg(not(exact_core_no_std))]
#[derive(Default)]
struct Domain {
    bytes: Vec<u8>,
    ends: Vec<u32>,
}
#[cfg(not(exact_core_no_std))]
impl Domain {
    fn append(&mut self, p: &Plan, b: &BindingsRow) -> bool {
        crate::code::binding_closed_values(p, b, |v| {
            self.bytes.extend_from_slice(v.as_str()?.as_bytes());
            self.ends.push(self.bytes.len().try_into().unwrap());
            Some(())
        })
        .is_some()
    }
}
#[cfg(not(exact_core_no_std))]
pub(crate) fn check_sheet(
    p: &Plan,
    n: &NodesRow,
    b: &BindingsRow,
    uikit: bool,
    a: &mut crate::Admission,
) {
    let mut role = Domain::default();
    let mut values = Domain::default();
    let mut closed = true;
    let mut popover = false;
    for prop in n.bindings.iter().map(|id| p.binding(id)) {
        match k::cp_native_sheet_request(packed(&prop)).unwrap() {
            2 => closed &= role.append(p, &prop),
            1 => popover = true,
            _ => {}
        }
    }
    let status = k::cp_check_sheet(
        b.id.into(),
        uikit,
        crate::sites::dialog_block(p, n),
        popover,
        closed,
        &role.bytes,
        &role.ends,
        values.append(p, b),
        &values.bytes,
        &values.ends,
    )
    .unwrap();
    match status {
        0 => {}
        1 => *a.missing.entry(crate::binding_name(b)).or_default() += 1,
        2 => a.count(format!("value.{}", crate::binding_name(b)), 1, false),
        _ => panic!("invalid domain transport"),
    }
}
pub fn scroll_edges(
    core: &exact_core::CoreSession,
    slot: exact_core::SlotId,
    margin: bool,
) -> [i32; 4] {
    use exact_core::style_ir::{StylePropId as P, StyleValue as V};
    let mut values = [0; 12];
    if let Some(style) = core.computed_style(slot) {
        let props = if margin {
            P::SCROLL_MARGIN
        } else {
            P::SCROLL_PADDING
        };
        for (row, key) in values.chunks_mut(3).zip(props) {
            row.copy_from_slice(&match style.extension(key) {
                Some(V::Length(n)) => [1, n, 0],
                Some(V::Points(bits)) => [2, bits as i32, 0],
                Some(V::Percent(b)) => [3, 0, b],
                Some(V::Calc(c)) => [4, c.length, c.basis_points],
                _ => [0; 3],
            });
        }
    }
    let port = core.scroll_port(slot);
    let (w, h) = port.as_ref().map_or((0., 0.), |p| (p.width, p.height));
    let mut dst = [0; 4];
    assert_eq!(
        k::cp_native_tables_scroll_edges(port.is_some(), w, h, margin, &values, &mut dst).unwrap(),
        0
    );
    dst
}
pub fn is_refresh_owner(t: u8) -> bool {
    k::cp_native_tables_is_refresh_owner(t).unwrap()
}
pub fn node_binds_refreshing(p: &Plan, n: &NodesRow) -> bool {
    let (mut rows, mut ends, mut code) = (Vec::new(), Vec::new(), Vec::new());
    for id in n.bindings.iter() {
        let b = p.binding(id);
        rows.push(packed(&b));
        code.extend_from_slice(p.code(b.expr));
        ends.push(code.len().try_into().unwrap());
    }
    k::cp_native_tables_node_binds_refreshing(&rows, &ends, &code).unwrap()
}
pub fn binding_is_refreshing(p: &Plan, id: BindingsId) -> bool {
    let b = p.binding(id);
    k::cp_native_tables_binding_is_refreshing(b.kind as u32, b.id.into(), p.code(b.expr)).unwrap()
}
