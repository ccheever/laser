//! @ref LLP 0049.016.003#revision — map register numbers before
//! validation and encoding. A lane or narrow write names the whole bank slot.
use super::{MachineLeaf, MachineLocation, Result, reg};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Registers {
    pub(super) x: [usize; 16],
    pub(super) v: [usize; 8],
}

impl Registers {
    pub(super) fn identity() -> Self {
        Self {
            x: std::array::from_fn(|i| i),
            v: std::array::from_fn(|i| i),
        }
    }

    pub(super) fn reg(&self, arg: &str, class: char, suffix: &str) -> Result<usize> {
        let r = reg(arg, class, suffix)?;
        Ok(match class {
            'x' | 'w' => self.x[r],
            'q' | 'v' | 'b' | 'h' | 's' | 'd' => self.v[r],
            _ => return Err("unsupported register class".into()),
        })
    }

    pub(super) fn location(&self, place: MachineLocation) -> MachineLocation {
        match place {
            MachineLocation::X(x) => MachineLocation::X(self.x[x]),
            MachineLocation::Lane(v, i) => MachineLocation::Lane(self.v[v], i),
        }
    }
}

impl MachineLeaf {
    pub(in super::super) fn bind(&self, body: &[&str], pairs: &[&str]) -> Result<(Self, String)> {
        if !self.block || !self.inline || self.pinned {
            return Err("bind needs an unpinned inline block".into());
        }
        let mut live = self.writes.clone();
        for place in self.inputs.iter().chain(&self.outputs) {
            live.insert(match place {
                MachineLocation::X(x) => format!("x{x}"),
                MachineLocation::Lane(v, _) => format!("v{v}"),
            });
        }
        if let Some(plan) = self.stores {
            live.insert(format!("x{}", plan.base));
        }
        let mut map = BTreeMap::new();
        let mut registers = Registers::identity();
        for pair in pairs.split(|t| *t == ",") {
            let &[src, "=", dst] = pair else {
                return Err("expected bind name(v0=v3,x1=x2)".into());
            };
            if !live.contains(src) || src == dst || map.insert(src, dst).is_some() {
                return Err(format!("unused, identity or duplicate bind source {src}"));
            }
            let class = if src.starts_with('x') { 'x' } else { 'v' };
            let id = reg(src, class, "")?;
            let target = reg(dst, class, "").map_err(|_| format!("invalid bind {src}={dst}"))?;
            match class {
                'x' => registers.x[id] = target,
                _ => registers.v[id] = target,
            }
        }
        let rename = |r: &String| map.get(r.as_str()).copied().unwrap_or(r).to_string();
        if live.iter().map(rename).collect::<BTreeSet<_>>().len() != live.len() {
            return Err("bind aliases occupied registers".into());
        }
        let units = self.layout.iter().map(|i| i.unit).collect::<Vec<_>>();
        let leaf = Self::parse_mapped(body, &units, true, &registers)?;
        if self.layout != leaf.layout
            || self.flags != leaf.flags
            || self.reads_flags != leaf.reads_flags
            || self.fields != leaf.fields
            || self.widening != leaf.widening
            || !self
                .outputs
                .iter()
                .map(|&p| registers.location(p))
                .eq(leaf.outputs.iter().copied())
            || self.writes.iter().map(rename).collect::<BTreeSet<_>>() != leaf.writes
        {
            return Err("bind changed the block interface or effects".into());
        }
        let description = map
            .iter()
            .map(|(a, b)| format!("{a}={b}"))
            .collect::<Vec<_>>()
            .join(",");
        Ok((leaf, description))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simultaneous_swap_tracks_all_widths_bases_and_effects() {
        // A read through x1 before a later write to w1. x10 is a distinct name.
        let body = [
            "inline",
            "inputs",
            "x1",
            "x10",
            "output",
            "x1",
            "\"ldr q0, [x1]\"",
            "\"cnt v1.16b, v0.16b\"",
            "\"uaddlv h0, v1.16b\"",
            "\"umov w1, v0.h[0]\"",
            "\"add x1, x10, x1\"",
        ];
        let base = MachineLeaf::parse(&body, &[1, 0], true).unwrap();
        let (actual, _) = base
            .bind(
                &body,
                &[
                    "v0", "=", "v1", ",", "x1", "=", "x10", ",", "x10", "=", "x1", ",", "v1", "=",
                    "v0",
                ],
            )
            .unwrap();
        let control = MachineLeaf::parse(
            &[
                "inline",
                "inputs",
                "x10",
                "x1",
                "output",
                "x10",
                "\"ldr q1, [x10]\"",
                "\"cnt v0.16b, v1.16b\"",
                "\"uaddlv h1, v0.16b\"",
                "\"umov w10, v1.h[0]\"",
                "\"add x10, x1, x10\"",
            ],
            &[1, 0],
            true,
        )
        .unwrap();
        assert_eq!(actual, control);
        for invalid in [
            "",
            "v0=v1",
            "x10=x1",
            "x1=v3",
            "v0=v8",
            "x1=x16",
            "x2=x0",
            "x1=x1",
            "v0=v2 v0=v3",
            "x1=x2 x10=x2",
            "v1=v2,",
            "w1=w2",
        ] {
            let text = invalid.replace(' ', " , ").replace('=', " = ");
            assert!(
                base.bind(&body, &text.split_whitespace().collect::<Vec<_>>())
                    .is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn result_store_base_sources_and_addresses_move_together() {
        let body = [
            "inline",
            "inputs",
            "x0",
            "stores",
            "x1",
            "\"ldp q0, q1, [x0]\"",
            "\"stp q0, q1, [x1]\"",
        ];
        let base = MachineLeaf::parse(&body, &[8], true).unwrap();
        let (actual, _) = base
            .bind(
                &body,
                &[
                    "x1", "=", "x14", ",", "v0", "=", "v7", ",", "x0", "=", "x15",
                ],
            )
            .unwrap();
        let control = MachineLeaf::parse(
            &[
                "inline",
                "inputs",
                "x15",
                "stores",
                "x14",
                "\"ldp q7, q1, [x15]\"",
                "\"stp q7, q1, [x14]\"",
            ],
            &[8],
            true,
        )
        .unwrap();
        assert_eq!(actual, control);
        assert!(base.bind(&body, &["x0", "=", "x1"]).is_err());
    }
}
