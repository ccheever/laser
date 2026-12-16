mod payload {
    include!("payload.rs");
}

trait DesignSites {
    fn borrow_sites(&self, loan: &mut payload::Loan);
}
impl DesignSites for Vec<serde_json::Value> {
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
    let mut dst =
        vec![0; (a.len() + b.len() + c.len() + d.len() + e.len() + 128).min(u32::MAX as usize)];
    let n = k::web_design_table(&a, &b, &c, &d, &e, &mut dst).unwrap();
    payload::resolve(&dst[..usize::try_from(n).unwrap()], values.leaves)
}
