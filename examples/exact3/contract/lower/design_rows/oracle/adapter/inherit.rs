use super::*;
use crate::dr_ffi as k;

fn word(n: usize) -> u32 {
    n.try_into().unwrap()
}

pub(super) fn dials(entries: &[ThemeEntry]) -> Vec<(String, forma::Kind)> {
    let flags: Vec<_> = entries.iter().map(|e| e.inherited as u8).collect();
    selected_dials(entries, &flags)
}

pub(super) fn selected_dials(entries: &[ThemeEntry], flags: &[u8]) -> Vec<(String, forma::Kind)> {
    assert_eq!(flags.len(), entries.len());
    let mut ids = vec![0; flags.len()];
    let n = k::cl_theme_inherit_dials(flags, &mut ids).unwrap();
    assert_ne!(n, u32::MAX, "invalid dial projection");
    #[cfg(test)]
    tests::record(|work| work.binding_visits += flags.len());
    ids[..n as usize]
        .iter()
        .map(|&i| {
            let e = &entries[i as usize];
            (e.name.clone(), e.kind)
        })
        .collect()
}

fn pack(dials: &[(String, forma::Kind)]) -> (Vec<u8>, Vec<u32>) {
    let mut data = vec![];
    let mut ids = vec![];
    for (name, k) in dials {
        ids.extend([word(data.len()), word(name.len()), *k as u32]);
        data.extend(name.as_bytes());
    }
    (data, ids)
}

fn styles(attr: &Attr) -> Vec<u8> {
    crate::tags::rows(attr).iter().map(|id| *id as u8).collect()
}

#[cfg(test)]
fn charge(w: &[u64]) {
    tests::record(|work| {
        work.comparisons += usize::try_from(w[0]).unwrap();
        work.hits += usize::try_from(w[1]).unwrap();
        work.misses += usize::try_from(w[2]).unwrap();
    });
}

pub(super) fn unsaid(
    dials: &[(String, forma::Kind)],
    attr: &Attr,
    #[cfg(test)] entries: &[ThemeEntry],
) -> bool {
    #[cfg(test)]
    if tests::seeded(tests::Seed::Unsaid) {
        return tests::legacy(entries, attr);
    }
    let (data, ids) = pack(dials);
    let s = match &attr.value {
        Expr::Str(s, _) => Some(s.as_bytes()),
        _ => None,
    };
    let mut w = [0; 3];
    let status = k::cl_theme_inherit(
        &data,
        &ids,
        s.is_some(),
        s.unwrap_or_default(),
        &styles(attr),
        &mut w,
    )
    .unwrap();
    #[cfg(test)]
    charge(&w);
    assert!(status <= 1);
    status == 1
}
pub(crate) fn unsaid_kind(kind: forma::Kind, attr: &Attr) -> bool {
    k::cl_theme_inherit_kind(kind as u32, &styles(attr)).unwrap()
}

impl Lowerer<'_> {
    pub(crate) fn inherited_attr(&self, attr: &Attr) -> bool {
        #[cfg(test)]
        {
            if tests::seeded(tests::Seed::InheritedAttr) {
                return tests::legacy(&self.theme, attr);
            }
            if tests::seeded(tests::Seed::Rebuild) {
                return unsaid(&dials(&self.theme), attr, &self.theme);
            }
        }
        unsaid(
            &self.inherited_dials,
            attr,
            #[cfg(test)]
            &self.theme,
        )
    }
    fn dr_partition(&self, attrs: &[Attr], mode: u32) -> Option<(Vec<Attr>, Vec<Attr>)> {
        let (mut data, ids) = pack(&self.inherited_dials);
        let mut words = vec![];
        let mut rows = vec![];
        for a in attrs {
            let r = styles(a);
            let (at, n) = match &a.value {
                Expr::Str(s, _) => {
                    let at = word(data.len());
                    data.extend(s.as_bytes());
                    (at, word(s.len()))
                }
                _ => (u32::MAX, 0),
            };
            words.extend([at, n, word(rows.len()), word(r.len())]);
            rows.extend(r);
        }
        let mut kept = vec![0; attrs.len()];
        let mut omitted = vec![0; attrs.len()];
        let mut w = [0; 5];
        let status = k::cl_theme_inherit_partition(
            &data,
            &ids,
            &words,
            &rows,
            mode,
            &mut kept,
            &mut omitted,
            &mut w,
        )
        .unwrap();
        #[cfg(test)]
        charge(&w);
        if status == 3 {
            return None;
        }
        assert_eq!(status, 0);
        let list = |v: &[u32], n: u64| {
            v[..usize::try_from(n).unwrap()]
                .iter()
                .map(|&i| attrs[i as usize].clone())
                .collect()
        };
        Some((list(&kept, w[3]), list(&omitted, w[4])))
    }

    pub(crate) fn without_inherited(&self, attrs: &[Attr]) -> Option<Vec<Attr>> {
        // Preserve the reference test's deliberate legacy and rebuild faults.
        #[cfg(test)]
        if [
            tests::Seed::InheritedAttr,
            tests::Seed::Unsaid,
            tests::Seed::Rebuild,
            tests::Seed::WithoutInherited,
        ]
        .into_iter()
        .any(tests::seeded)
        {
            let legacy = tests::seeded(tests::Seed::WithoutInherited);
            let old = |a: &Attr| {
                if legacy {
                    tests::legacy(&self.theme, a)
                } else {
                    self.inherited_attr(a)
                }
            };
            return ((legacy || !self.inherited_dials.is_empty()) && attrs.iter().any(old))
                .then(|| attrs.iter().filter(|a| !old(a)).cloned().collect());
        }
        self.dr_partition(attrs, 0).map(|p| p.0)
    }
    pub(crate) fn partition_inherited(
        &self,
        attrs: &[Attr],
        keep_omitted: bool,
    ) -> (Vec<Attr>, Vec<Attr>) {
        self.dr_partition(attrs, 1 + u32::from(keep_omitted))
            .unwrap()
    }
}
