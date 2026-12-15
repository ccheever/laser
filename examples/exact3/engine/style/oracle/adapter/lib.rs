use exact_core_engine::{CoreEngine, DataPath, DevStyleSnapshot};
use exact_engine_api::Node;
use exact_kernel_style::{row_json::row_json, RowValue, StyleId};
use exact_plan::Plan;
use exact_style_api::*;
use serde_json::Value as Json;
include!(concat!(env!("K_ABI"), "/style.rs"));
#[cfg(test)]
mod core_tests;
mod omitted;
mod selection;
mod table;

// K slice lengths and offsets are 32-bit on both back ends.
fn extent(count: usize, stride: u32, prefix: u32) -> Result<usize, String> {
    let size = ffi::base_extent(u64::try_from(count).unwrap(), stride, prefix).unwrap();
    usize::try_from(size).map_err(|_| "K slice length exceeds u32".to_string())
}

pub use table::SelectionTable;

fn diagnostic(code: u32, node: Node, text: &str, near: &[u32]) -> String {
    let mut dst = vec![0; text.len() + 256];
    let n = ffi::es_trace_error(code, node, text.as_bytes(), near, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
pub fn style_property(property: &str) -> Result<StyleId, String> {
    extent(property.len(), 1, 256)?;
    let mut near = [0; 3];
    let row = |id: u32| StyleId::ALL.into_iter().find(|x| *x as u32 == id).unwrap();
    match ffi::es_property(property.as_bytes(), &mut near).unwrap() {
        code @ (256 | 257) => Err(diagnostic(code, 0, property, &near)),
        id => Ok(row(id)),
    }
}
pub trait StyleRead {
    fn style_trace(&mut self, node: Node, property: &str) -> Result<StyleTrace, String>;
    fn style_trace_from(
        &mut self,
        node: Node,
        property: &str,
        bytes: &[u8],
    ) -> Result<StyleTrace, String>;
}
impl<const D: bool, const E: bool, const R: bool, const S: u32> StyleRead for CoreEngine<D, E, R, S>
where
    Self: DataPath,
{
    fn style_trace(&mut self, node: Node, property: &str) -> Result<StyleTrace, String> {
        trace(self, node, property, None)
    }
    fn style_trace_from(
        &mut self,
        node: Node,
        property: &str,
        bytes: &[u8],
    ) -> Result<StyleTrace, String> {
        trace(self, node, property, Some(bytes))
    }
}
fn trace<const D: bool, const E: bool, const R: bool, const S: u32>(
    engine: &mut CoreEngine<D, E, R, S>,
    node: Node,
    property: &str,
    provided: Option<&[u8]>,
) -> Result<StyleTrace, String>
where
    CoreEngine<D, E, R, S>: DataPath,
{
    let step = |stage, ok| ffi::es_trace_start(provided.is_some(), stage, ok).unwrap();
    let mut bytes = vec![];
    let mut snapshot = None;
    let mut table = None;
    let mut stage = step(0, true);
    loop {
        match stage {
            1 => {
                bytes = engine.read_development(|_, app| {
                    let (p, m) = contract::compile_path_mapped(&app.join("app.contract"))
                        .map_err(|e| e.to_string())?;
                    m.selection_table(&p.encode(), app)
                })?
            }
            2 => snapshot = Some(engine.style_snapshot()?),
            3 => {
                table = Some(
                    SelectionTable::read(
                        provided.unwrap_or(&bytes),
                        &snapshot.as_ref().unwrap().plan().encode(),
                    )
                    .map_err(|e| diagnostic(step(stage, false), node, &e, &[]))?,
                )
            }
            4 => {
                let snap = snapshot.unwrap();
                return read_trace(&snap, snap.plan(), node, property, &table.unwrap());
            }
            _ => unreachable!(),
        }
        stage = step(stage, true)
    }
}

fn range(table: &SelectionTable, kind: u8, key: u64) -> Option<StyleRange> {
    let s = table.get(kind, key)?;
    let [line, col, end_line, end_col] = s.position;
    Some(StyleRange {
        file: s.path.clone(),
        start: s.range[0],
        end: s.range[1],
        line,
        col,
        end_line,
        end_col,
    })
}
pub fn read_trace(
    s: &DevStyleSnapshot,
    plan: &Plan,
    mut node: Node,
    property: &str,
    table: &SelectionTable,
) -> Result<StyleTrace, String> {
    let row = style_property(property)?;
    let mut trace = vec![];
    loop {
        let n = s.node(node).ok_or_else(|| diagnostic(9, node, "", &[]))?;
        let from = n.source_of(row).map(|v| s.map_back(v));
        let mut raw = String::new();
        row_json(row, n.computed(row), &mut raw);
        let points = matches!(
            n.computed(row),
            RowValue::Dimension(exact_kernel_style::Dimension::Points(_))
        );
        let mut dst = vec![0; extent(raw.len(), 8, 64)?];
        let len = ffi::es_value(
            raw.as_bytes(),
            row as _,
            points,
            &mut vec![0; extent(raw.len(), 4, 4)?],
            &mut vec![0; raw.len()],
            &mut dst,
        )
        .unwrap();
        if len == u32::MAX {
            return Err(diagnostic(13, node, "", &[]));
        }
        dst.truncate(len as _);
        let value = String::from_utf8(dst).unwrap();
        let site = s.site_of(node).map(|v| v.0);
        let key = site.map(|id| ffi::es_key(id, row as _).unwrap());
        let mut selection = key
            .map(|k| selection::resolve(s, node, k, table))
            .transpose()?
            .flatten();
        let at = |kind| key.and_then(|k| range(table, kind, k));
        let mut sites = [0];
        let mut kind = ffi::es_site(0, false, &mut sites).unwrap();
        let mut step = 1;
        while kind != 0 {
            let found = key.and_then(|k| table.get(kind as u8, k)).is_some();
            kind = ffi::es_site(step, found, &mut sites).unwrap();
            step += 1;
        }
        let selected = selection
            .as_ref()
            .and_then(|sel| sel.winner.map(|w| &sel.candidates[w]));
        let condition = matches!(
            selection.as_ref().and_then(|sel| sel.inputs.first()),
            Some(SelectionInput::Condition { .. })
        );
        let applying = site.and_then(|i| range(table, 0, i as u64));
        let mut req = [0; 2];
        let id = ffi::es_origin(
            from.unwrap_or_default(),
            node,
            sites[0],
            from.is_some(),
            site.is_some(),
            n.starts(row),
            selected.is_some(),
            condition,
            applying.is_some(),
            &mut req,
        )
        .unwrap();
        let mut origin = match id {
            1 => StyleOrigin::Inherited {
                node: from.unwrap(),
                property: property.into(),
            },
            2 | 3 => StyleOrigin::Default {
                owner: if id == 2 {
                    DefaultOwner::Platform
                } else {
                    DefaultOwner::Css
                },
            },
            4 => StyleOrigin::Authored {
                range: at(3).unwrap(),
            },
            5 => StyleOrigin::Shared {
                declaration: at(4).unwrap(),
                applying: at(7).unwrap(),
            },
            6 => StyleOrigin::ComponentDefault {
                range: at(5).unwrap(),
            },
            7 | 8 => return Err(diagnostic(id, node, property, &[])),
            9 => StyleOrigin::Authored {
                range: selected.unwrap().clone(),
            },
            10 => StyleOrigin::Shared {
                declaration: selected.unwrap().clone(),
                applying: applying.unwrap(),
            },
            _ => return Err(diagnostic(id, node, "", &[])),
        };
        if req[0] == 1 {
            if let Some(record) = key.map(|k| table.omitted(k)).transpose()?.flatten() {
                origin = StyleOrigin::Omitted {
                    record,
                    default: Box::new(origin),
                }
            }
        } else if req[0] == 3 {
            if let Some((names, text)) = s.row_token(node, row) {
                let scheme = n.color_scheme_dark();
                let context = ffi::es_context(
                    !names.is_empty(),
                    scheme.is_some(),
                    scheme.unwrap_or_default(),
                    s.viewport_dark(),
                )
                .unwrap();
                let name = match context & 1 {
                    1 => names[0].clone(),
                    _ => text,
                };
                let mut theme = vec![];
                extent(plan.theme.len(), 1, 0)?;
                let mut ends = vec![];
                for t in &plan.theme {
                    let part = plan.str(t.name).as_bytes();
                    let end = extent(theme.len() + part.len(), 1, 0)?;
                    ends.push(u32::try_from(end).unwrap());
                    theme.extend_from_slice(part);
                }
                let i = ffi::es_theme(&theme, &ends, name.as_bytes()).unwrap();
                if i != u32::MAX {
                    let dark = context & 2 != 0;
                    let modes = s.modes_of_view(node);
                    let t = &table.2;
                    let mut fields = [0; 3];
                    let mut links = vec![];
                    match ffi::es_links(
                        &t.buf,
                        &t.t,
                        i,
                        u64::try_from(s.tuple_at(node)).map_err(|_| "tuple index too large")?,
                        dark,
                        modes.is_some(),
                        &mut fields,
                    )
                    .unwrap()
                    {
                        code @ (1 | 2) => return Err(diagnostic(code, node, "", &[])),
                        3 => {}
                        4 => {
                            while let Some(link) = range(
                                table,
                                6,
                                ffi::es_key(
                                    i,
                                    u32::try_from(links.len()).map_err(|_| "too many links")?,
                                )
                                .unwrap(),
                            ) {
                                links.push(link)
                            }
                        }
                        5 => {
                            links = t.ranges(fields[2])?;
                            selection = Some(SelectedDeclaration {
                                candidates: t.ranges(fields[0])?,
                                winner: Some(fields[1] as _),
                                inputs: modes
                                    .unwrap()
                                    .into_iter()
                                    .map(|(axis, value)| SelectionInput::Mode { axis, value })
                                    .collect(),
                            });
                        }
                        _ => return Err(diagnostic(12, node, "", &[])),
                    }
                    if ffi::es_binding(0, 0, false, false, !links.is_empty()).unwrap() == 3 {
                        return Err(diagnostic(3, node, &name, &[]));
                    }
                    origin = StyleOrigin::Token {
                        name,
                        binding: Box::new(origin),
                        links,
                    }
                }
            }
        }
        trace.push(StyleValue {
            selection,
            node,
            property: property.into(),
            value,
            origin,
        });
        if req[0] != 2 {
            return Ok(trace);
        }
        node = req[1]
    }
}
