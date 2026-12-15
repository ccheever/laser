use crate::{ffi, request, Evaluation, Form, Reads, Value, Verdict, MAX_READS, MAX_SETS};
impl Form<'_> {
    pub fn footprint(&self) -> Footprint {
        let mut fp = [0; 24];
        let mut digest = [0; 32];
        assert_eq!(
            ffi::op_footprint(self.bytes(), &mut fp, &mut digest).unwrap(),
            0
        );
        Footprint {
            effect: effect(fp[0]),
            form_digest: digest,
            params: fp[1] as u8,
            codes: fp[2] as u8,
            key_reads: fp[3] as u8,
            set_count: fp[4] as u8,
            total_set_fields: fp[5] as u8,
            read_collections: core::array::from_fn(|i| fp[7 + i] as u16),
            read_collection_count: fp[6] as usize,
            write_collections: core::array::from_fn(|i| fp[16 + i] as u16),
            write_collection_count: fp[15] as usize,
        }
    }
}
fn effect(n: u64) -> EffectClass {
    [EffectClass::ReadOnly, EffectClass::Mutating][n as usize]
}
impl CommitReceipt {
    pub fn to_hex(&self) -> [u8; 64] {
        let mut bytes = [0; 64];
        assert!(ffi::op_to_hex(&self.0, &mut bytes).unwrap());
        bytes
    }
    pub fn from_hex(s: &str) -> Option<Self> {
        let mut bytes = [0; 32];
        ffi::op_from_hex(s.as_bytes(), &mut bytes)
            .unwrap()
            .then_some(Self(bytes))
    }
}

fn run<'a, R: Reads<'a>>(
    f: &Form<'a>,
    a: &[Value<'a>],
    r: &R,
    p: Option<&DelegationPolicy>,
    expected: Option<CommitReceipt>,
    nonce: Option<u64>,
    mode: u64,
    ev: &mut Evaluation<'a, R::Row>,
) -> Result<Result<DryRun, DelegationDenial>, R::Error> {
    let mut policy = [0; 7];
    policy[0] = mode;
    policy[1] = nonce.is_some() as u64;
    policy[2] = nonce.unwrap_or(0);
    let mut packed = crate::Buffer::<u64, 1031>::new(0);
    if let Some(p) = p {
        policy[3] = p.ceiling as u64;
        policy[4] = p.max_changed_rows as u64;
        policy[5] = p.max_changed_fields as u64;
        if let Some(allowed) = p.allowed_collections {
            policy[6] = 1;
            packed.extend(&policy);
            for &c in allowed {
                packed.extend(&[c as u64]);
            }
        }
    }
    if packed.len == 0 {
        packed.extend(&policy);
    }
    let (w, receipt) = request(f, a, r, ev, packed.slice(), expected)?;
    let changed_rows = w[12] as usize;
    let changed_fields = w[13] as usize;
    let limit = w[11] as usize;
    use DelegationDenial::*;
    Ok(match w[10] {
        0 => Ok(DryRun {
            verdict: ev.verdict.unwrap(),
            effect: effect(w[14]),
            changed_rows,
            changed_fields,
            receipt,
        }),
        1 => Err(WriteNotPermitted),
        2 => Err(ReceiptRequired),
        3 => Err(ReceiptDrifted {
            actual_verdict: ev.verdict.unwrap(),
            actual_changed_rows: changed_rows,
            actual_changed_fields: changed_fields,
        }),
        4 => Err(CollectionNotAllowed {
            collection: limit as u16,
        }),
        5 => Err(RowBudgetExceeded {
            changed_rows,
            limit,
        }),
        6 => Err(FieldBudgetExceeded {
            changed_fields,
            limit,
        }),
        _ => unreachable!(),
    })
}

pub fn dry_run_with_nonce<'a, R: Reads<'a>>(
    f: &Form<'a>,
    a: &[Value<'a>],
    r: &R,
    n: Option<u64>,
    ev: &mut Evaluation<'a, R::Row>,
) -> Result<DryRun, R::Error> {
    Ok(run(f, a, r, None, None, n, 1, ev)?.unwrap())
}
pub fn dry_run_authorized_with_nonce<'a, R: Reads<'a>>(
    f: &Form<'a>,
    a: &[Value<'a>],
    r: &R,
    p: &DelegationPolicy,
    n: Option<u64>,
    ev: &mut Evaluation<'a, R::Row>,
) -> Result<Result<DryRun, DelegationDenial>, R::Error> {
    run(f, a, r, Some(p), None, n, 2, ev)
}
pub fn authorize_and_evaluate_with_nonce<'a, R: Reads<'a>>(
    f: &Form<'a>,
    a: &[Value<'a>],
    r: &R,
    p: &DelegationPolicy,
    approval: Option<CommitReceipt>,
    n: Option<u64>,
    ev: &mut Evaluation<'a, R::Row>,
) -> Result<Result<DryRun, DelegationDenial>, R::Error> {
    run(f, a, r, Some(p), approval, n, 4, ev)
}
pub fn verify_receipt_with_nonce<'a, R: Reads<'a>>(
    f: &Form<'a>,
    a: &[Value<'a>],
    r: &R,
    approval: CommitReceipt,
    n: Option<u64>,
    ev: &mut Evaluation<'a, R::Row>,
) -> Result<ReceiptCheck, R::Error> {
    Ok(match run(f, a, r, None, Some(approval), n, 3, ev)? {
        Ok(d) => ReceiptCheck::Valid(d),
        Err(DelegationDenial::ReceiptDrifted {
            actual_verdict,
            actual_changed_rows,
            actual_changed_fields,
        }) => ReceiptCheck::Drifted {
            actual_verdict,
            actual_changed_rows,
            actual_changed_fields,
        },
        _ => unreachable!(),
    })
}
pub fn probe_affordances_with_nonce<'a, R: Reads<'a>>(
    candidates: &[Candidate<'a>],
    r: &R,
    p: Option<&DelegationPolicy>,
    nonce: Option<u64>,
    ev: &mut Evaluation<'a, R::Row>,
    out: &mut [ProbeEntry],
) -> Result<usize, R::Error> {
    let mut completed = 0;
    for (candidate, entry) in candidates.iter().zip(out) {
        let affordance = match run(
            candidate.form,
            candidate.arguments,
            r,
            p,
            None,
            nonce,
            2,
            ev,
        )? {
            Err(e) => Affordance::Denied(e),
            Ok(d) => match d.verdict {
                Verdict::Changed | Verdict::Unchanged => Affordance::Ready {
                    effect: d.effect,
                    changes: d.verdict == Verdict::Changed,
                    changed_rows: d.changed_rows,
                    changed_fields: d.changed_fields,
                    receipt: d.receipt,
                },
                Verdict::Refused(code) => Affordance::Refused { code },
                Verdict::NotHeld => Affordance::NotHeld,
                Verdict::Arguments => Affordance::InvalidArguments,
                Verdict::Stored { slot, field } => Affordance::StoredMismatch { slot, field },
                Verdict::Fault => Affordance::Fault,
            },
        };
        *entry = ProbeEntry {
            id: candidate.id,
            affordance,
        };
        completed += 1;
    }
    Ok(completed)
}
