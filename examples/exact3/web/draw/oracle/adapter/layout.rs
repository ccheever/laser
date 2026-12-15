use crate::draw_ffi as k;
use contract::SourceMap;
use exact_plan::{Plan, SurfaceArgsMode, SurfacesId};
use std::path::Path;
#[path = "draw_wire.rs"]
pub(crate) mod wire;

pub(crate) fn result(
    mut call: impl FnMut(&mut [u32], &mut [u8]) -> Result<i64, k::LaserError>,
) -> (Vec<u8>, [u32; 3]) {
    let mut dst = vec![0; 1024];
    loop {
        let mut meta = [0; 3];
        let n = call(&mut meta, &mut dst).unwrap();
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        let length = usize::try_from(n).expect("invalid drawing ABI input");
        assert!(length <= dst.len());
        dst.truncate(length);
        return (dst, meta);
    }
}
pub(crate) fn text(data: Vec<u8>) -> String {
    String::from_utf8(data).unwrap()
}
pub(crate) fn selected_text(s: &[u8], other: &[u8], mode: u32, id: u32) -> String {
    text(result(|_, dst| k::web_draw_selected(s, other, mode, id, dst)).0)
}
pub struct Layout {
    pub(crate) raw: Vec<u8>,
}
impl Layout {
    pub fn from_contract(entry: &Path, name: &str) -> Result<Self, String> {
        let (plan, map) = contract::compile_path_mapped_with_omissions(entry, false)
            .map_err(|errors| contract::format_compile_errors(&errors))?;
        Self::selected(&plan, &map, |n| n == name)?
            .pop()
            .map(|(_, v)| v)
            .ok_or_else(|| selected_text(name.as_bytes(), entry.to_string_lossy().as_bytes(), 4, 0))
    }
    pub fn rust(&self) -> String {
        text(result(|info, dst| k::web_layout_rust(&self.raw, info, dst)).0)
    }
    pub(crate) fn selected(
        plan: &Plan,
        map: &SourceMap,
        selected: impl Fn(&str) -> bool,
    ) -> Result<Vec<(String, Self)>, String> {
        let mut input = Vec::new();
        for (i, surface) in plan.surfaces.iter().enumerate() {
            let name = plan.str(surface.name);
            if !selected(name) {
                continue;
            }
            wire::bytes(&mut input, name.as_bytes());
            let signature = map.surface_signature(SurfacesId(i as u32));
            input.push(
                if surface.mode == SurfaceArgsMode::Named && surface.args.len != 0 {
                    1
                } else if signature.is_none() {
                    2
                } else {
                    0
                },
            );
            wire::bytes(&mut input, &wire::wire(signature.unwrap_or_default()));
        }
        let (data, meta) = result(|info, dst| k::web_draw_select_calls(&input, info, dst));
        if meta[0] != 0 {
            return Err(text(data));
        }
        let mut data = data.as_slice();
        let mut rows = Vec::new();
        while !data.is_empty() {
            let name = text(crate::drawing::take(&mut data).to_vec());
            let raw = crate::drawing::take(&mut data).to_vec();
            rows.push((name, Self { raw }));
        }
        Ok(rows)
    }
}
