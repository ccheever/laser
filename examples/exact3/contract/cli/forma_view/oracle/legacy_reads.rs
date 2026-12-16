use crate::fv::Loan;
pub(crate) fn base_reads(f: &exact_forma::Folding, name: &str, tuple: Option<usize>) -> Loan {
    let mut loan = Loan::default();
    loan.text(name);
    for t in &f.tokens {
        loan.text(&t.name);
        if let Some(index) = tuple {
            let by = &t.by_tuple;
            if let Some((edges, bases)) = by.at.get(index).and_then(|&i| by.reads.get(i as usize)) {
                loan.num(bases.len().try_into().unwrap());
                loan.num(edges.len().try_into().unwrap());
                for b in bases {
                    loan.text(b)
                }
                for &id in edges {
                    loan.text(&f.tokens[id as usize].name)
                }
            } else {
                loan.num(0);
                loan.num(0)
            }
        } else {
            loan.num(t.bases.len().try_into().unwrap());
            loan.num(t.names.len().try_into().unwrap());
            for b in t.bases.iter().chain(&t.names) {
                loan.text(b)
            }
        }
    }
    loan
}
pub(crate) fn shadow_loan(rows: &[exact_forma::Shadow]) -> Loan {
    use exact_forma::ShadowLength;
    let mut l = Loan::default();
    for r in rows {
        l.num(r.inset as u32);
        l.opt(r.color.as_ref().map(|c| c.css()).as_deref());
        l.num(r.lengths.len().try_into().unwrap());
        for term in &r.lengths {
            l.text(&term.css());
            match term {
                ShadowLength::Px(n) => {
                    let bits = n.to_bits();
                    l.num(bits as u32);
                    l.num((bits >> 32) as u32)
                }
                ShadowLength::Base(_) => {
                    l.opt(None);
                    l.opt(None)
                }
            }
        }
    }
    l
}

