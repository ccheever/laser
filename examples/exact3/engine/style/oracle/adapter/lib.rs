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
pub use table::SelectionTable;

pub fn style_property(property: &str) -> Result<StyleId, String> {
    let mut near = [0; 3];
    let row = |id: u32| StyleId::ALL.into_iter().find(|x| *x as u32 == id).unwrap();
    match ffi::es_property(property.as_bytes(), &mut near).unwrap() {
        256 => Err(format!(
            "`{property}` is a property, not a style; choose a schema style property"
        )),
        257 => Err(format!(
            "no schema style property `{property}`; near names: {}",
            near.map(|i| row(i).name()).join(", ")
        )),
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
                    .map_err(|e| {
                        if step(stage, false) == 6 {
                            format!("{e}; reopen before reading origins")
                        } else {
                            e
                        }
                    })?,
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
        let n = s
            .node(node)
            .ok_or_else(|| format!("no node {node} is mounted"))?;
        let from = n.source_of(row).map(|v| s.map_back(v));
        let mut raw = String::new();
        row_json(row, n.computed(row), &mut raw);
        let points = matches!(
            n.computed(row),
            RowValue::Dimension(exact_kernel_style::Dimension::Points(_))
        );
        let mut dst = vec![0; raw.len() * 8 + 64];
        let len = ffi::es_value(
            raw.as_bytes(),
            row as _,
            points,
            &mut vec![0; 4 * raw.len() + 4],
            &mut vec![0; raw.len()],
            &mut dst,
        )
        .unwrap();
        if len == u32::MAX {
            return Err("invalid computed style".into());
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
        let mut sites = 0;
        for (i, kind) in [3, 4, 7, 5].into_iter().enumerate() {
            if key.and_then(|k| table.get(kind, k)).is_some() {
                sites |= 1 << i;
            }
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
            sites,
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
            7 => {
                return Err(
                    "a shared style has no applying range; rebuild development sites".into(),
                )
            }
            8 => {
                return Err(format!(
                    "style property `{property}` has no origin; rebuild development sites"
                ))
            }
            9 => StyleOrigin::Authored {
                range: selected.unwrap().clone(),
            },
            10 => StyleOrigin::Shared {
                declaration: selected.unwrap().clone(),
                applying: applying.unwrap(),
            },
            _ => return Err("missing applying declaration".into()),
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
                let name = names.first().cloned().unwrap_or(text);
                let mut theme = vec![];
                let ends: Vec<_> = plan
                    .theme
                    .iter()
                    .map(|t| {
                        theme.extend_from_slice(plan.str(t.name).as_bytes());
                        theme.len() as u32
                    })
                    .collect();
                let i = ffi::es_theme(&theme, &ends, name.as_bytes()).unwrap();
                if i != u32::MAX {
                    let dark = n.color_scheme_dark().unwrap_or(s.viewport_dark());
                    let modes = s.modes_of_view(node);
                    let t = &table.2;
                    let mut fields = [0; 3];
                    let mut links = vec![];
                    match ffi::es_links(
                        &t.buf,
                        &t.t,
                        i,
                        s.tuple_at(node) as _,
                        dark,
                        modes.is_some(),
                        &mut fields,
                    )
                    .unwrap()
                    {
                        1 => return Err(
                            "losing declaration claimed as token winner; rebuild development sites"
                                .into(),
                        ),
                        2 => return Err("missing effective mode".into()),
                        3 => {}
                        4 => {
                            while let Some(link) =
                                range(table, 6, ffi::es_key(i, links.len() as _).unwrap())
                            {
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
                        _ => return Err("invalid selected token".into()),
                    }
                    if ffi::es_binding(0, 0, false, false, !links.is_empty()).unwrap() == 3 {
                        return Err(format!(
                            "token `{name}` has no source range; rebuild development sites"
                        ));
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
