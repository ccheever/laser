// Borrow the K document and materialize the public Rust return types.
use crate::{ffi::*, policy::*, Grant, GrantSet, Presence};
use std::collections::{BTreeMap, BTreeSet};
struct Doc {
    j: Vec<u32>,
    d: Vec<u8>,
    rows: Vec<u32>,
    t: Vec<u8>,
}
impl Doc {
    fn field(&self, i: u32, key: &str) -> u32 {
        gr_field(&self.j, &self.d, i, key.as_bytes()).unwrap()
    }
    fn children(&self, i: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(Some(self.j[i as usize + 2]), |&v| {
            Some(self.j[v as usize + 3])
        })
        .take_while(|&v| v != 0)
    }
    fn text(&self, i: u32, offset: usize) -> String {
        let r = &self.j[i as usize + offset..];
        String::from_utf8(self.d[r[0] as usize..(r[0] + r[1]) as usize].to_vec()).unwrap()
    }
    fn grants(&self, i: u32) -> GrantSet {
        let a = self.j[i as usize + 8] as usize;
        let n = self.j[i as usize + 9] as usize;
        crate::views::grants(&self.rows[a..a + 8 * n], &self.t)
    }
    fn strings(&self, i: u32) -> BTreeSet<String> {
        self.children(i).map(|v| self.text(v, 6)).collect()
    }
    fn limits(&self, i: u32) -> BTreeMap<String, CarrierBudgetSpec> {
        self.children(i)
            .map(|v| {
                let cap = |k| {
                    let field = gr_limit(&self.j, &self.d, v, k).unwrap();
                    (field != 0).then(|| gr_integer(&self.j, &self.d, field).unwrap())
                };
                (
                    self.text(v, 4),
                    CarrierBudgetSpec {
                        max_calls: cap(0),
                        max_request_bytes: cap(1),
                        max_response_bytes: cap(2),
                        max_bytes_out: cap(3),
                        max_concurrent: cap(4).map(|x| u32::try_from(x).unwrap()),
                    },
                )
            })
            .collect()
    }
    fn policy(&self, root: u32) -> AppGrantPolicy {
        let app_node = self.field(root, "app");
        let app = self.grants(app_node);
        let app_secret_presence = app
            .iter()
            .filter_map(|g| {
                let Grant::SecretKeep(name) = g else {
                    return None;
                };
                let v = gr_presence_value(&self.j, &self.d, app_node, name.as_bytes()).unwrap();
                (v != 0).then(|| (name.clone(), Presence::unpack(v)))
            })
            .collect();
        let mut runner_entitlements = BTreeSet::new();
        let mut entry = 0;
        loop {
            entry = gr_ent_next(&self.j, &self.d, app_node, entry).unwrap();
            if entry == 0 {
                break;
            }
            runner_entitlements.insert(RunnerEntitlement {
                cap: self.text(self.field(entry, "cap"), 6),
                target: self.text(self.field(entry, "target"), 6),
            });
        }
        let packages = self
            .children(self.field(root, "packages"))
            .map(|pkg| {
                let allow = self.field(pkg, "allowImporters");
                let allow_importers = if allow == 0 {
                    PackageGrantConfig::default().allow_importers
                } else {
                    self.strings(allow)
                };
                (
                    self.text(pkg, 4),
                    PackageGrantConfig {
                        allow_importers,
                        inject_globals: self.strings(self.field(pkg, "injectGlobals")),
                        grants: self.grants(self.field(pkg, "grants")),
                        limits: self.limits(self.field(pkg, "limits")),
                    },
                )
            })
            .collect();
        AppGrantPolicy {
            version: u32::try_from(
                gr_integer(&self.j, &self.d, self.field(root, "version")).unwrap(),
            )
            .unwrap(),
            app,
            app_secret_presence,
            runner_entitlements,
            packages,
            limits: self.limits(self.field(root, "limits")),
        }
    }
}
pub(crate) fn parse_policy_json(input: &str) -> Result<AppGrantPolicy, String> {
    let n = input.len();
    let mut doc = Doc {
        j: vec![0; 12 * (n + 2)],
        d: vec![0; n],
        rows: vec![0; 8 * (n / 8 + 1)],
        t: vec![0; 8 * n + 128],
    };
    let mut err = vec![0; 4 * n + 1024];
    let v = gr_document(
        input.as_bytes(),
        &mut doc.j,
        &mut doc.d,
        &mut doc.rows,
        &mut doc.t,
        &mut err,
    )
    .unwrap();
    if v >> 32 != 0 {
        assert_ne!(v >> 32, u32::MAX as u64);
        err.truncate((v >> 32) as usize);
        return Err(String::from_utf8(err).unwrap());
    }
    Ok(doc.policy(v as u32))
}
