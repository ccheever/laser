mod payload {
    include!("payload.rs");
}

trait DesignSites {
    fn fits(&self, _left: &mut usize) -> bool {
        true
    }
    fn paged(&self, _limit: usize) -> serde_json::Value {
        let mut v = payload::Loan::default();
        self.borrow_sites(&mut v);
        payload::resolve(&v.render(3), v.leaves)
    }
    fn borrow_sites(&self, loan: &mut payload::Loan);
}
impl DesignSites for Vec<serde_json::Value> {
    fn fits(&self, left: &mut usize) -> bool {
        self.iter().all(|v| payload::fits(v, left, 1))
    }
    fn paged(&self, limit: usize) -> serde_json::Value {
        serde_json::Value::Array(self.iter().map(|v| payload::paged(v, limit, 1)).collect())
    }
    fn borrow_sites(&self, loan: &mut payload::Loan) {
        loan.array(self);
    }
}

impl DesignSites for crate::paint_ranges::Shift {
    fn borrow_sites(&self, loan: &mut payload::Loan) {
        let (text, entries) = self.design_fields();
        loan.rows.extend([3, 0]);
        for event in entries.chunks_exact(4) {
            let at = event[0] as usize;
            loan.string(5, &text[at..at + event[1] as usize]);
            match event[2] {
                0 => loan.string(6, &text[event[3] as usize..]),
                1 => loan.rows.extend([9, event[3] as u64]),
                2 => loan.rows.extend([10, event[3] as u64]),
                _ => unreachable!(),
            }
        }
        loan.rows.extend([4, 0]);
    }
}
fn table(
    styles: &std::collections::BTreeMap<usize, String>,
    sites: &impl DesignSites,
    hash: &str,
    dials: &[(usize, &str)],
    css: Option<&String>,
) -> serde_json::Value {
    table_bounded(styles, sites, hash, dials, css, 8 << 20)
}
fn table_bounded(
    styles: &std::collections::BTreeMap<usize, String>,
    sites: &impl DesignSites,
    hash: &str,
    dials: &[(usize, &str)],
    css: Option<&String>,
    limit: usize,
) -> serde_json::Value {
    let mut left = limit;
    let mut fits = |s: &str| {
        let n = s.len().saturating_add(32);
        if n > left {
            return false;
        }
        left -= n;
        true
    };
    if !fits(hash)
        || !fits(css.map_or("", String::as_str))
        || !styles.values().all(|s| fits(s))
        || !dials.iter().all(|(_, s)| fits(s))
        || !sites.fits(&mut left)
    {
        // Let K select the public fields even when no single byte loan
        // can hold the table. Fill each typed slot from bounded K results.
        let mut result = envelope(
            b"{}",
            b"[]",
            br#""""#,
            if dials.is_empty() { b"" } else { b"[]" },
            if css.is_some() { br#""""# } else { b"" },
            Vec::new(),
        );
        let dest = result["styles"].as_object_mut().unwrap();
        for (i, v) in styles {
            let obj = payload::value(&payload::payload(1, &[], &[*i as u64, 0]));
            let key = obj.as_object().unwrap().keys().next().unwrap().clone();
            dest.insert(key, payload::string(v, limit).into());
        }
        result["sites"] = sites.paged(limit);
        result["inputs_sha256"] = payload::string(hash, limit).into();
        if let Some(dst) = result.get_mut("dial_sites") {
            for (i, v) in dials {
                let mut pair = payload::value(&payload::payload(2, &[], &[*i as u64, 0]));
                pair[0][1] = payload::string(v, limit).into();
                dst.as_array_mut().unwrap().push(pair[0].take());
            }
        }
        if let Some(sheet) = css {
            result["edit_css"] = payload::string(sheet, limit).into()
        }
        return result;
    }
    let mut items = payload::Loan::default();
    for (index, style) in styles {
        items.string(*index as u64, style);
    }
    let a = items.render(1);
    let mut values = payload::Loan::default();
    sites.borrow_sites(&mut values);
    let b = values.render(3);
    let c = payload::payload(0, hash.as_bytes(), &[]);
    let mut labels = payload::Loan::default();
    for (index, label) in dials {
        labels.string(*index as u64, label);
    }
    let d = if dials.is_empty() {
        Vec::new()
    } else {
        labels.render(2)
    };
    let e = css
        .map(|s| payload::payload(0, s.as_bytes(), &[]))
        .unwrap_or_default();
    envelope(&a, &b, &c, &d, &e, values.leaves)
}

fn envelope(
    a: &[u8],
    b: &[u8],
    c: &[u8],
    d: &[u8],
    e: &[u8],
    leaves: Vec<serde_json::Value>,
) -> serde_json::Value {
    let mut dst = vec![0; a.len() + b.len() + c.len() + d.len() + e.len() + 128];
    let n = k::web_design_table(a, b, c, d, e, &mut dst).unwrap();
    payload::resolve(&dst[..usize::try_from(n).unwrap()], leaves)
}
