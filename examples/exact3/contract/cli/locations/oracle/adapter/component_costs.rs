use super::SourceMap;
use exact_plan::{Code, Plan};

fn pair(start: u32, len: u32) -> u64 {
    u64::from(start) | (u64::from(len) << 32)
}
fn code(c: Code) -> u64 {
    pair(c.offset, c.len)
}

impl SourceMap {
    fn cost_rows(&self, plan: Option<&Plan>) -> Vec<(String, usize, usize)> {
        let mut names = vec![];
        let mut instances = vec![];
        for i in &self.sites.instances {
            instances.extend([
                names.len() as u32,
                i.component.len() as u32,
                i.parent.unwrap_or_default(),
                u32::from(i.parent.is_some()),
            ]);
            names.extend(i.component.as_bytes());
        }
        let sites = &self.sites;
        let nodes: Vec<_> = sites.nodes.iter().map(|n| n.instance).collect();
        let mut dst = vec![0; 4 * sites.instances.len()];
        let owners =
            |rows: &[contract_lower::Declared]| rows.iter().map(|d| d.instance).collect::<Vec<_>>();
        let n = if let Some(p) = plan {
            cli_k::cli_source_map_component_code_costs(
                &names,
                &instances,
                &nodes,
                &p.nodes
                    .iter()
                    .flat_map(|r| {
                        [
                            pair(r.bindings.start, r.bindings.len),
                            pair(r.handlers.start, r.handlers.len),
                            r.surface.map_or(u32::MAX, |s| s.0) as u64,
                        ]
                    })
                    .collect::<Vec<_>>(),
                &p.bindings.iter().map(|r| code(r.expr)).collect::<Vec<_>>(),
                &p.handlers
                    .iter()
                    .map(|r| pair(r.args.start, r.args.len))
                    .collect::<Vec<_>>(),
                &p.args.iter().map(|r| code(r.expr)).collect::<Vec<_>>(),
                &p.surfaces
                    .iter()
                    .map(|r| pair(r.args.start, r.args.len))
                    .collect::<Vec<_>>(),
                &p.surface_args
                    .iter()
                    .map(|r| code(r.expr))
                    .collect::<Vec<_>>(),
                &p.looks
                    .iter()
                    .flat_map(|r| [r.node.0 as u64, pair(r.bindings.start, r.bindings.len)])
                    .collect::<Vec<_>>(),
                &owners(&sites.slots),
                &owners(&sites.actions),
                &owners(&sites.derives),
                &sites.regions,
                &p.slots.iter().map(|r| code(r.init)).collect::<Vec<_>>(),
                &p.actions.iter().map(|r| code(r.body)).collect::<Vec<_>>(),
                &p.derives.iter().map(|r| code(r.body)).collect::<Vec<_>>(),
                &p.resources
                    .iter()
                    .flat_map(|r| {
                        [
                            pair(r.args.start, r.args.len),
                            pair(r.each.start, r.each.len),
                            pair(r.gate.start, r.gate.len),
                        ]
                    })
                    .collect::<Vec<_>>(),
                &p.regions
                    .iter()
                    .flat_map(|r| [code(r.subject), code(r.key)])
                    .collect::<Vec<_>>(),
                p.code.len() as u64,
                &mut dst,
            )
        } else {
            cli_k::cli_source_map_component_costs(&names, &instances, &nodes, &mut dst)
        }
        .unwrap();
        assert_ne!(n, -4, "region sites are from another plan");
        let n = usize::try_from(n).unwrap();
        dst[..4 * n]
            .chunks_exact(4)
            .map(|r| {
                let a = r[0] as usize;
                let b = a + r[1] as usize;
                (
                    std::str::from_utf8(&names[a..b]).unwrap().to_string(),
                    r[2] as usize,
                    r[3] as usize,
                )
            })
            .collect()
    }

    /// Instance and expanded node counts per component.
    pub fn component_costs(&self) -> Vec<(String, usize, usize)> {
        self.cost_rows(None)
    }
    /// Expanded code bytes and instance counts by component.
    pub fn component_code_costs(&self, plan: &Plan) -> Vec<(String, usize, usize)> {
        self.cost_rows(Some(plan))
    }
}
