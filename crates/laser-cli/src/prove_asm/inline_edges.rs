//! @ref LLP 0049.016.005#revision — an emission request and an
//! observable entry policy are separate. Never infer the latter.
use super::{BoundModule, Settings, is_valid_symbol_prefix, jstr};
use std::collections::{BTreeMap, BTreeSet};

type Edge = [String; 2];

#[derive(Default)]
pub(super) struct Plan {
    counts: BTreeMap<Edge, usize>,
}

impl Plan {
    pub(super) fn parse(
        list: Option<&str>,
        group: Option<&str>,
        value_calls: bool,
    ) -> Result<Self, String> {
        let Some(list) = list else {
            return Ok(Self::default());
        };
        let group = group.ok_or("--inline-edge needs --codegen-group")?;
        if value_calls {
            return Err("--inline-edge excludes --value-calls".into());
        }
        let mut plan = Self::default();
        let bad = "--inline-edge expects module.caller=module.callee pairs";
        for pair in list.split(',') {
            let (caller, callee) = pair.split_once('=').ok_or(bad)?;
            for name in [caller, callee] {
                let (module, function) = name.split_once('.').ok_or(bad)?;
                if !is_valid_symbol_prefix(module) || !is_valid_symbol_prefix(function) {
                    return Err(bad.into());
                }
                if !group.split(',').any(|m| m == module) {
                    return Err(format!("--inline-edge {name} is outside --codegen-group"));
                }
            }
            if plan
                .counts
                .insert([caller.into(), callee.into()], 0)
                .is_some()
            {
                return Err(format!("duplicate --inline-edge {pair}"));
            }
            if plan.counts.len() > 32 {
                return Err("--inline-edge accepts at most 32 edges".into());
            }
        }
        plan.budget()?;
        Ok(plan)
    }

    pub(super) fn check(
        &self,
        settings: &Settings<'_>,
        units: &[BoundModule<'_>],
    ) -> Result<(), String> {
        for [caller, callee] in self.counts.keys() {
            for name in [caller, callee] {
                let (m, f) = name.split_once('.').unwrap();
                let function = units
                    .iter()
                    .map(|u| u.module())
                    .find(|u| u.name == m)
                    .and_then(|u| u.functions.iter().find(|item| item.name == f))
                    .ok_or_else(|| format!("--inline-edge unknown function {name}"))?;
                if name != caller {
                    continue;
                }
                let root = !self.counts.keys().any(|edge| &edge[1] == caller);
                if function.is_pub && !function.export_abi {
                    return Err(format!(
                        "--inline-edge public caller {caller} is not an export"
                    ));
                }
                if root && !function.is_pub {
                    return Err(format!(
                        "--inline-edge root {caller} must be a public export"
                    ));
                }
                if function.is_pub
                    && !(settings
                        .leaves
                        .is_some_and(|s| s.split(',').any(|l| l == caller))
                        || settings
                            .loop_words
                            .as_ref()
                            .is_some_and(|q| q.caller == caller)
                        || settings
                            .entries
                            .as_ref()
                            .is_some_and(|req| req.calls.contains_key(caller.as_str())))
                {
                    return Err(format!(
                        "--inline-edge public caller {caller} needs --require-object-leaf, --require-loop-words or --require-linked-call"
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn for_module(&self, module: &str) -> BTreeSet<Edge> {
        self.counts
            .keys()
            .filter(|[caller, _]| caller.split_once('.').unwrap().0 == module)
            .cloned()
            .collect()
    }

    pub(super) fn record(
        &mut self,
        module: &str,
        sites: &BTreeMap<Edge, usize>,
    ) -> Result<(), String> {
        for (edge, n) in &mut self.counts {
            let [caller, callee] = edge;
            if caller.split_once('.').unwrap().0 == module {
                *n = sites.get(edge).copied().filter(|&i| i > 0).ok_or_else(|| {
                    format!("--inline-edge {caller}={callee} has no emitted status call")
                })?;
            }
        }
        self.budget()
    }

    // A path with two calls to a child inherits that child's work twice.
    // Before a module emits we use one as the lower bound for each request.
    fn budget(&self) -> Result<(), String> {
        let mut pending = self
            .counts
            .keys()
            .map(|e| e[0].as_str())
            .collect::<BTreeSet<_>>();
        let mut totals = BTreeMap::new();
        while !pending.is_empty() {
            let Some(node) = pending.iter().copied().find(|&node| {
                !self
                    .counts
                    .keys()
                    .any(|[a, b]| a == node && pending.contains(b.as_str()))
            }) else {
                return Err("--inline-edge request contains a cycle".into());
            };
            let mut total = 0usize;
            for ([a, b], &count) in &self.counts {
                if a == node {
                    let nested: usize = totals.get(b.as_str()).copied().unwrap_or(0);
                    total = (1 + nested)
                        .checked_mul(count.max(1))
                        .and_then(|n| total.checked_add(n))
                        .filter(|&n| n <= 256)
                        .ok_or_else(|| {
                            format!("--inline-edge exceeds 256 requested call copies at {node}")
                        })?;
                }
            }
            pending.remove(node);
            totals.insert(node, total);
        }
        Ok(())
    }

    pub(super) fn evidence(&self) -> String {
        if self.counts.is_empty() {
            return String::new();
        }
        let list = self
            .counts
            .iter()
            .map(|([a, b], n)| {
                format!(
                    r#"{{"caller":{},"callee":{},"status_assignments":{n}}}"#,
                    jstr(a),
                    jstr(b)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#""inline_edges":[{list}],"inline_scope":"Clang call-site requests before optimization. See separate entry checks.","#
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(list: &str) -> Result<Plan, String> {
        Plan::parse(Some(list), Some("a,b"), false)
    }

    #[test]
    fn require_grouped_direct_acyclic_edges() {
        let ok = "a.top=b.middle,b.middle=b.inner";
        assert!(plan(ok).is_ok());
        assert!(Plan::parse(Some(ok), None, false).is_err());
        assert!(Plan::parse(Some(ok), Some("a,b"), true).is_err());
        for bad in [
            "",
            "a.x",
            "a.x=",
            "=b.y",
            "a.x=x",
            "a.x=b.y,",
            "a.x=bad.y",
            "a.x=b.y=b.z",
            "a.x=b.y,a.x=b.y",
            "a.x=a.x",
            "a.x=b.y,b.y=a.x",
            "a.x=a.y,b.x=b.y,b.y=b.x",
        ] {
            assert!(plan(bad).is_err(), "{bad}");
        }
        let many = |n| {
            (0..n)
                .map(|i| format!("a.x=b.y{i}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        assert!(plan(&many(32)).is_ok());
        assert!(plan(&many(33)).is_err());
    }

    #[test]
    fn expansion_counts_diamonds_and_repeated_sites() {
        let mut p = plan("a.f=b.x,a.f=b.y,b.x=b.z,b.y=b.z").unwrap();
        let set = |n| {
            BTreeMap::from([
                (["b.x".into(), "b.z".into()], n),
                (["b.y".into(), "b.z".into()], n),
            ])
        };
        p.record("b", &set(127)).unwrap(); // 2 + 2*127
        assert!(p.record("a", &BTreeMap::new()).is_err());
        assert!(p.record("b", &set(128)).is_err());
        assert!(p.record("b", &set(usize::MAX)).is_err());
        let mut p = plan("a.f=b.x,b.x=b.z").unwrap();
        p.record("b", &BTreeMap::from([(["b.x".into(), "b.z".into()], 7)]))
            .unwrap();
        assert!(
            p.record("a", &BTreeMap::from([(["a.f".into(), "b.x".into()], 33)]))
                .is_err()
        );
    }
}
