use crate::windows_abi::{self as k, append, bytes, paths};
use std::path::{Path, PathBuf};

pub(super) const MOTION_HOOKS: &str = include_str!(concat!(env!("WINDOWS_WORK"), "/motion.swift"));

pub(super) fn emit_effect_hooks(out: &mut String, hooks: &super::swift_hooks::SwiftHooks) {
    append(out, |dst| {
        k::at_emit_effect_hooks(hooks.scroll_edge, hooks.refresh, hooks.motion, dst)
    });
}

pub(super) fn select(
    plan: &exact_plan::Plan,
    canvas: bool,
    resident: bool,
    dynamic_core: bool,
    sources: &mut Vec<PathBuf>,
) -> crate::Result<bool> {
    let press = exact_core_link::plan_uses_press_feedback(plan);
    let animations = exact_core_link::plan_uses_animations(plan);
    let data =
        bytes(|dst| k::at_motion_select(canvas, resident, dynamic_core, press, animations, dst));
    if data[0] == 2 {
        return Err(String::from_utf8(data[1..].to_vec()).unwrap().into());
    }
    paths(&crate::root(), sources, &data[1..]);
    Ok(data[0] != 0)
}

pub(super) fn emit_wire_sources(
    out: &Path,
    tier2: bool,
    box_shadow: bool,
    motion: bool,
    sources: &mut Vec<PathBuf>,
) -> crate::Result<()> {
    let flags = tier2 as u32 | ((box_shadow as u32) << 1) | ((motion as u32) << 2);
    let mut job = [0; 6];
    let mut pending = None;
    let mut error = None;
    loop {
        let request =
            k::at_motion_wire_step(flags, 1, job[1], job[2], error.is_some(), &mut job).unwrap();
        if job[3] != 0 {
            sources.push(pending.take().unwrap());
        }
        if request == 0 {
            return Ok(());
        }
        if request == 4 {
            return Err(error.unwrap());
        }
        let name = bytes(|dst| k::at_motion_wire_name(request, dst));
        let path = out.join(std::str::from_utf8(&name).unwrap());
        let wires = [
            exact_scene::EXGL_SWIFT,
            exact_scene::SHADOW_SWIFT,
            exact_scene::MOTION_SWIFT,
        ];
        error = std::fs::write(&path, wires[request as usize - 1])
            .err()
            .map(|e| crate::Failure::from(e.to_string()));
        pending = Some(path);
    }
}
