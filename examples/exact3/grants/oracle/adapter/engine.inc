// Rust layout and buffer loans for the K policy engine.
#[cfg(test)]
use crate::FetchTarget;
use crate::{ffi::*, Grant, GrantSet, Presence};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

impl Default for PackageGrantConfig {
    fn default() -> Self {
        Self {
            inject_globals: Default::default(),
            allow_importers: [APP_PRINCIPAL.into()].into(),
            grants: GrantSet::none(),
            limits: Default::default(),
        }
    }
}
impl CarrierBudgetSpec {
    fn words(&self) -> [u64; 6] {
        let mut w = [0; 6];
        for (i, v) in [
            self.max_calls,
            self.max_request_bytes,
            self.max_response_bytes,
            self.max_bytes_out,
            self.max_concurrent.map(u64::from),
        ]
        .into_iter()
        .enumerate()
        {
            if let Some(v) = v {
                w[i] = v;
                w[5] |= 1 << i;
            }
        }
        w
    }
    pub fn is_within_ceiling(&self, ceiling: &Self) -> bool {
        gr_ceiling(&self.words(), &ceiling.words()).unwrap()
    }
}
fn limits(map: &BTreeMap<String, CarrierBudgetSpec>) -> BTreeMap<&str, Value> {
    map.iter().map(|(k,v)|{
 let mut entry=json!({"maxCalls":v.max_calls,"maxRequestBytes":v.max_request_bytes,"maxResponseBytes":v.max_response_bytes,"maxBytesOut":v.max_bytes_out,"maxConcurrent":v.max_concurrent});
 entry.as_object_mut().unwrap().retain(|_,v|!v.is_null());
 (k.as_str(),entry)
 }).collect()
}
fn string(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}
fn errors(bytes: &[u8]) -> Vec<String> {
    bytes.split(|&b| b == 255).map(string).collect()
}

#[derive(Default)]
struct Tape {
    j: Vec<u32>,
    d: Vec<u8>,
    rows: Vec<u32>,
    t: Vec<u8>,
    schemes: Vec<String>,
    cursor: [u32; 3],
    dst: Vec<u8>,
}
impl Tape {
    fn attach(
        &mut self,
        p: &AppGrantPolicy,
        graph: Option<&ModuleGraphInput>,
        snapshot: Option<&ResolvedPolicy>,
    ) -> Result<u32, Vec<String>> {
        if self.schemes.is_empty() {
            self.schemes = ["", "http", "https", "ws", "wss", "ftp"]
                .map(str::to_owned)
                .into();
        }
        let (mut rows, t) = crate::subsumes::encode(
            p.app
                .iter()
                .chain(p.packages.values().flat_map(|x| x.grants.iter())),
            &mut self.schemes,
        );
        for row in rows.chunks_exact_mut(8) {
            for offset in &mut row[4..7] {
                *offset = offset
                    .checked_add(u32::try_from(self.t.len()).expect("payload exceeds u32"))
                    .expect("offset exceeds u32");
            }
        }
        self.rows.extend(rows);
        self.t.extend(t);
        let app: Vec<_> = p
            .runner_entitlements
            .iter()
            .map(|v| json!({"cap":v.cap,"target":v.target}))
            .collect();
        let presence: BTreeMap<_, _> = p
            .app_secret_presence
            .iter()
            .map(|(k, v)| {
                let mut words = vec![json!((v.policy as u32 + 1) | ((v.optional as u32) << 3))];
                words.extend(v.words.iter().map(|x| json!(x)));
                (k, words)
            })
            .collect();
        let packages:BTreeMap<_,_>=p.packages.iter().map(|(k,v)|(k,json!({"injectGlobals":v.inject_globals,"allowImporters":v.allow_importers,"grants":v.grants.iter().count(),"limits":limits(&v.limits)}))).collect();
        // JSON frames transport only. gr_typed consumes enum rows and independent
        // presence directly, without subjecting them to the grants.json schema.
        let mut meta = json!({"app":app,"count":p.app.iter().count(),"version":p.version,"presence":presence,"limits":limits(&p.limits),"packages":packages});
        if let Some(r) = snapshot {
            let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
            for (k, v) in &r.privileged_edges {
                edges.entry(k).or_default().push(v);
            }
            meta["resolved"] = json!([r.covered_package_hashes, edges]);
        }
        let s = serde_json::to_vec(&meta).unwrap();
        let g = graph
            .map(|g| serde_json::to_vec(&json!([g.packages, g.edges])).unwrap())
            .unwrap_or_default();
        let n = s.len() + g.len() + 2;
        self.j.resize(self.j.len() + 24 * n, 0);
        self.d.resize(self.d.len() + n, 0);
        self.dst.resize(
            self.dst.len() + 8192 + 8 * (n + self.t.len() + self.rows.len()),
            0,
        );
        loop {
            let mut buf = vec![0; self.dst.len()];
            let v = gr_typed(
                &s,
                &g,
                &self.rows,
                &self.t,
                &mut self.cursor,
                &mut self.j,
                &mut self.d,
                &mut buf,
                &mut self.dst,
            )
            .unwrap();
            let len = (v >> 32) as u32;
            if len == 0 {
                return Ok(v as u32);
            }
            if len != u32::MAX {
                return Err(errors(&self.dst[..len as usize]));
            }
            self.grow();
        }
    }
    fn grow(&mut self) {
        let n = self.dst.len() * 2;
        assert!(n <= u32::MAX as usize);
        self.dst.resize(n, 0);
    }
    fn children(&self, i: u32) -> impl Iterator<Item = u32> + '_ {
        std::iter::successors(Some(self.j[i as usize + 2]), |&v| {
            Some(self.j[v as usize + 3])
        })
        .take_while(|&v| v != 0)
    }
    fn text(&self, i: u32, offset: usize) -> String {
        let r = &self.j[i as usize + offset..];
        string(&self.d[r[0] as usize..(r[0] + r[1]) as usize])
    }
    fn app(&self, root: u32) -> u32 {
        gr_field(&self.j, &self.d, root, b"app").unwrap()
    }
}
impl AppGrantPolicy {
    pub fn empty() -> Self {
        Self::parse_json(r#"{"version":1}"#).unwrap()
    }
    pub fn parse_json(input: &str) -> Result<Self, String> {
        parse::parse_policy_json(input)
    }
    pub fn resolve(&self, graph: &ModuleGraphInput) -> Result<ResolvedPolicy, Vec<String>> {
        let mut a = Tape::default();
        let root = a.attach(self, Some(graph), None)?;
        let g = a.j[root as usize + 11];
        let hashes = a.j[g as usize + 2];
        let edges = gr_allowed_imports(&a.j, root).unwrap();
        let mut r = ResolvedPolicy {
            policy: self.clone(),
            privileged_packages: Default::default(),
            covered_package_hashes: Default::default(),
            allowed_imports: Default::default(),
            privileged_edges: Default::default(),
            compile_policy_digest: a.dst[..32].try_into().unwrap(),
            resolved_policy_digest: a.dst[32..64].try_into().unwrap(),
        };
        for i in a.children(hashes) {
            let flags = a.j[i as usize + 10];
            if flags & 1 != 0 {
                r.privileged_packages.insert(a.text(i, 4));
            }
            if flags & 3 != 0 {
                r.covered_package_hashes.insert(a.text(i, 4), a.text(i, 6));
            }
        }
        for i in a.children(edges) {
            let key = a.text(i, 4);
            for v in a.children(i) {
                let target = a.text(v, 6);
                if a.j[v as usize + 10] != 0 {
                    r.privileged_edges.insert((key.clone(), target.clone()));
                }
                r.allowed_imports
                    .entry(key.clone())
                    .or_default()
                    .insert(target);
            }
        }
        Ok(r)
    }
}
impl ResolvedPolicy {
    fn view(&self) -> (Tape, u32) {
        let mut a = Tape::default();
        let root = a.attach(&self.policy, None, None).unwrap();
        (a, root)
    }
    pub fn policy(&self) -> &AppGrantPolicy {
        &self.policy
    }
    pub fn allowed_imports(&self) -> &BTreeMap<String, BTreeSet<String>> {
        &self.allowed_imports
    }
    pub fn grants_for_principal(&self, principal: &str) -> &GrantSet {
        let (a, root) = self.view();
        let id = gr_principal(&a.j, &a.d, root, principal.as_bytes()).unwrap();
        static EMPTY: std::sync::OnceLock<GrantSet> = std::sync::OnceLock::new();
        if id == 0 {
            EMPTY.get_or_init(GrantSet::none)
        } else if id == a.app(root) {
            &self.policy.app
        } else {
            &self.policy.packages[principal].grants
        }
    }
    pub fn allows_capability_binding(&self, principal: &str, cap_spec: &str) -> bool {
        let (a, root) = self.view();
        gr_binding(
            &a.j,
            &a.d,
            root,
            &a.rows,
            &a.t,
            principal.as_bytes(),
            cap_spec.as_bytes(),
        )
        .unwrap()
    }
    pub fn package_budget(&self, principal: &str, family: &str) -> Option<&CarrierBudgetSpec> {
        let (a, root) = self.view();
        if gr_principal(&a.j, &a.d, root, principal.as_bytes()).unwrap() == a.app(root) {
            return None;
        }
        (gr_budget(&a.j, &a.d, root, principal.as_bytes(), family.as_bytes()).unwrap() != 0)
            .then(|| &self.policy.packages[principal].limits[family])
    }
    pub fn app_budget(&self, family: &str) -> Option<&CarrierBudgetSpec> {
        let (a, root) = self.view();
        (gr_budget(
            &a.j,
            &a.d,
            root,
            APP_PRINCIPAL.as_bytes(),
            family.as_bytes(),
        )
        .unwrap()
            != 0)
            .then(|| &self.policy.limits[family])
    }
    fn digests(&self) -> Vec<u8> {
        [self.compile_policy_digest, self.resolved_policy_digest].concat()
    }
}
impl ApprovedDeployRecord {
    pub fn from_artifacts(ibc_bytes: &[u8], policy: &ResolvedPolicy) -> Self {
        let mut out = [0; 96];
        assert!(gr_approval(ibc_bytes, &policy.digests(), &mut out).unwrap());
        Self {
            ibc_sha256: out[..32].try_into().unwrap(),
            compile_policy_digest: out[32..64].try_into().unwrap(),
            resolved_policy_digest: out[64..].try_into().unwrap(),
        }
    }
    pub fn verify_module_load(
        &self,
        ibc_bytes: &[u8],
        policy: &ResolvedPolicy,
    ) -> Result<(), String> {
        let mut out = [0; 256];
        let n = gr_verify_load(
            ibc_bytes,
            &policy.digests(),
            &[
                self.ibc_sha256,
                self.compile_policy_digest,
                self.resolved_policy_digest,
            ]
            .concat(),
            &mut out,
        )
        .unwrap();
        if n == 0 {
            Ok(())
        } else {
            Err(string(&out[..n as usize]))
        }
    }
}
pub fn canonical_grant_label(grant: &Grant) -> String {
    crate::views::row(grant, 0)
}
impl PolicyDiff {
    fn counts(&self) -> [u32; 5] {
        [
            self.added.len(),
            self.widened.len(),
            self.content_changed.len(),
            self.narrowed.len(),
            self.removed.len(),
        ]
        .map(|x| u32::try_from(x).expect("diff count exceeds u32"))
    }
    pub fn requires_human_approval(&self) -> bool {
        gr_diff_has(&self.counts(), true).unwrap()
    }
    pub fn is_empty(&self) -> bool {
        !gr_diff_has(&self.counts(), false).unwrap()
    }
}
pub fn diff_resolved(before: &ResolvedPolicy, after: &ResolvedPolicy) -> PolicyDiff {
    let mut a = Tape::default();
    let x = a.attach(&before.policy, None, Some(before)).unwrap();
    let y = a.attach(&after.policy, None, Some(after)).unwrap();
    let mut diff = PolicyDiff::default();
    loop {
        let n = gr_diff(&a.j, &a.d, x, y, &a.rows, &a.t, &mut a.dst).unwrap() as u32;
        if n == u32::MAX {
            a.grow();
            continue;
        }
        if n != 0 {
            for rec in a.dst[..n as usize].split(|&b| b == 255) {
                let mut fields = rec.split(|&b| b == 254);
                let dest = match fields.next().unwrap() {
                    b"0" => &mut diff.added,
                    b"1" => &mut diff.widened,
                    b"2" => &mut diff.content_changed,
                    b"3" => &mut diff.narrowed,
                    b"4" => &mut diff.removed,
                    _ => unreachable!(),
                };
                dest.push(DiffEntry {
                    scope: string(fields.next().unwrap()),
                    detail: string(fields.next().unwrap()),
                });
            }
        }
        return diff;
    }
}
pub fn validate_ota_ceiling(
    store_ceiling: &StoreCeiling,
    ota_policy: &ResolvedPolicy,
) -> Result<(), Vec<String>> {
    let (mut a, root) = ota_policy.view();
    let mut store = AppGrantPolicy::empty();
    store.runner_entitlements = store_ceiling.runner_entitlements.clone();
    store.limits = store_ceiling.limits.clone();
    let c = a.attach(&store, None, None).unwrap();
    let (wr, wt) = crate::subsumes::encode(store_ceiling.app.iter(), &mut a.schemes);
    loop {
        let n = gr_ota(
            &a.j,
            &a.d,
            root,
            c,
            &a.rows,
            &a.t,
            &wr,
            u32::try_from(wr.len() / 8).expect("grant count exceeds u32"),
            &wt,
            &mut a.dst,
        )
        .unwrap();
        if n == u32::MAX {
            a.grow();
            continue;
        }
        return if n == 0 {
            Ok(())
        } else {
            Err(errors(&a.dst[..n as usize]))
        };
    }
}
