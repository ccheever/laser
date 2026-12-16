use super::*;
use crate::{at_sources as k, source_views::project};
pub(super) const IMAGE_EDGES: &str = include_str!(concat!(env!("AT_SOURCES_DIR"), "/edges.swift"));

pub(super) fn uses_symbol_paint(plan: &exact_plan::Plan) -> bool {
    k::at_sources_symbol_paint(&project(plan).bindings).unwrap()
}

pub(super) fn uses_edges(plan: &exact_plan::Plan) -> bool {
    k::at_sources_edges(&project(plan).bindings).unwrap()
}

pub(super) fn attach_sources(sources: &mut Vec<PathBuf>, image_load: bool) {
    let names = k::bytes(|dst| k::at_sources_attach(image_load, dst));
    let base = root();
    sources.extend(
        names
            .split_terminator('\0')
            .map(|s| k::path(&base, |b, d| k::at_sources_join(b, s.as_bytes(), d))),
    );
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct ImageEvents {
    load: bool,
    error: bool,
}

impl ImageEvents {
    pub(super) fn select(plan: &exact_plan::Plan, images: bool, all: bool) -> Self {
        let v = project(plan);
        let bits = k::at_sources_select(&v.nodes, &v.events, images, all).unwrap();
        Self {
            load: bits & 1 != 0,
            error: bits & 2 != 0,
        }
    }
    pub(super) fn any(self) -> bool {
        k::at_sources_any(self.load, self.error).unwrap()
    }
    pub(super) fn emit(self, out: &mut String) {
        out.push_str(&k::bytes(|dst| {
            k::at_sources_emit(self.load, self.error, dst)
        }));
    }
}

pub fn plan_uses_image_load(plan: &exact_plan::Plan) -> bool {
    let v = project(plan);
    k::at_plan_uses_image_load(&v.nodes, &v.events).unwrap()
}

pub(super) fn image_api() -> Result<(String, String)> {
    image_api_from(include_str!("../../../include/Session.h"))
}

fn image_api_from(source: &str) -> Result<(String, String)> {
    let read = |swift| -> Result<String> {
        let mut status = [0];
        let bytes =
            k::bytes(|dst| k::at_sources_image_api(source.as_bytes(), swift, &mut status, dst));
        match status[0] {
            0 => Ok(bytes),
            1 => Err(bytes.into()),
            _ => Err("image API storage unavailable".into()),
        }
    };
    Ok((read(false)?, read(true)?))
}

pub(super) fn refresh_assets(bundle: &Path, app_dir: &Path, copy: bool) -> Result<()> {
    assets(
        &k::path(app_dir, k::at_sources_asset_dir),
        &k::path(bundle, k::at_sources_asset_dir),
        copy,
        false,
    )
}
pub(super) fn copy_assets(from: &Path, to: &Path) -> Result<()> {
    assets(from, to, true, true)
}

fn assets(from: &Path, to: &Path, copy: bool, direct: bool) -> Result<()> {
    let mut job = [0; 3];
    let mut action = 0;
    let mut ok = true;
    let mut failure = None;
    loop {
        let sequence = job[2];
        action = k::at_sources_assets(&mut job, 1, sequence, action, copy, direct, ok).unwrap();
        let answer = match action {
            1 => Ok(to.is_dir()),
            2 => fs::remove_dir_all(to)
                .map(|_| true)
                .map_err(|e| Failure::from(e.to_string())),
            3 => Ok(from.is_dir()),
            4 => resident::copy_dir(from, to, false).map(|_| true),
            5 => return Ok(()),
            6 => return Err(failure.unwrap()),
            _ => unreachable!("asset request identity"),
        };
        ok = answer.unwrap_or_else(|e| {
            failure = Some(e);
            false
        });
    }
}
