use crate::{css_sheet::output, file_map, plan::Plan, webcss_k as k};
use exact_plan::{BindingKind, EventKind};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Default)]
pub(crate) struct Motion {
    pub(crate) enabled: bool,
    flags: u32,
}

fn emit(flags: u32, part: u32) -> String {
    output(if part == 4 { 32768 } else { 512 }, |dst| {
        k::web_motion_emit(flags, part, dst).unwrap()
    })
}

pub(crate) fn fix() -> String {
    emit(0, 3)
}
pub(crate) fn helper() -> String {
    emit(0, 2)
}
pub(crate) fn is_motion_event(kind: EventKind) -> bool {
    k::web_css_motion_event(kind as u32).unwrap()
}

impl Motion {
    pub(crate) fn enabled(&self) -> bool {
        k::web_css_motion_enabled(self.flags).unwrap()
    }
    pub(crate) fn detect(plan: &exact_plan::Plan) -> Self {
        let handlers: Vec<_> = plan.handlers.iter().map(|h| h.event as u32).collect();
        let bindings: Vec<_> = plan
            .bindings
            .iter()
            .map(|b| {
                let prop = b.kind == BindingKind::Prop;
                let gesture = prop
                    && b.id == exact_kernel_style::PropId::Dataset as u16
                    && crate::events::binding_declares_gesture(plan, b.expr);
                u32::from(b.id) | ((prop as u32) << 16) | ((gesture as u32) << 17)
            })
            .collect();
        let flags = k::web_css_motion_detect(&handlers, &bindings).unwrap();
        crate::css_sheet::observed();
        Self {
            enabled: k::web_css_motion_enabled(flags).unwrap(),
            flags,
        }
    }
    pub(crate) fn init(
        app: &Path,
        plan: &mut Plan,
        census: &mut crate::census::Census,
        assets: &mut BTreeMap<String, Vec<u8>>,
        inputs: &mut BTreeMap<String, Vec<u8>>,
    ) -> Result<(), String> {
        plan.facts.motion = Self::detect(plan);
        census.motion = plan.facts.motion.clone();
        let flags = census.motion.flags;
        let request = k::web_css_motion_request(flags).unwrap();
        let wasm = match request {
            0 => return Ok(()),
            1 | 2 => locate_motion_wasm(app, request == 2)?,
            status => panic!("invalid motion request {status}"),
        };
        publish(flags, &wasm, assets, inputs);
        Ok(())
    }
}

fn publish(flags: u32, wasm: &[u8], assets: &mut file_map::Files, inputs: &mut file_map::Files) {
    let a = file_map::flat(assets);
    let b = file_map::flat(inputs);
    let mut files = vec![0; a.len() + wasm.len() + 32768];
    let mut hashes = vec![0; b.len() + 64];
    let mut sizes = [0; 2];
    loop {
        let status =
            k::web_css_motion_publish(flags, wasm, &a, &b, &mut files, &mut hashes, &mut sizes)
                .unwrap();
        if status == -1 {
            files.resize(files.len().checked_mul(2).unwrap(), 0);
            hashes.resize(hashes.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        assert_eq!(status, 0);
        (*assets, *inputs) = (
            file_map::unflat(&files[..sizes[0] as usize]),
            file_map::unflat(&hashes[..sizes[1] as usize]),
        );
        return;
    }
}

pub(crate) fn runtime(plan: &Plan) -> String {
    let flags = plan.facts.motion.flags;
    let rule = emit(flags, 1);
    if !rule.is_empty() {
        plan.facts.part_rules.borrow_mut().insert(rule);
    }
    emit(flags, 0)
}

pub(crate) fn dynamic_style(
    plan: &Plan,
    id: exact_plan::BindingsId,
    b: &exact_plan::BindingsRow,
    scope: &crate::expr::Scope,
    shaped: bool,
    census: &mut crate::census::Census,
    site: &str,
) -> Result<Option<String>, String> {
    let style = u32::from(b.id);
    let kind = k::web_css_motion_kind(style).unwrap();
    if kind == 0 {
        return Ok(None);
    }
    let value = if kind == 2 {
        census.expression(plan, b.expr, scope, site)
    } else {
        String::new()
    };
    let result = output(value.len() + 40, |dst| {
        k::web_css_motion_style(style, value.as_bytes(), dst).unwrap()
    });
    if shaped || kind == 1 {
        Ok(Some(result))
    } else {
        crate::bindings::value(plan, b.expr, scope, id, result, census).map(Some)
    }
}
