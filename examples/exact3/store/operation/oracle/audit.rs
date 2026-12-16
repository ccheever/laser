// Inputs from the independent audit. This module is attached only to the
// instrumented copy, and gets its expected bytes and errors from Exact3.
use super::*;
use exact_operation::form::Builder;

#[test]
fn instruction_boundary() {
    let text = "t".repeat(256);
    let mut b = Builder::new(&[], 1);
    for _ in 0..24 {
        for op in [
            Instruction::Text(&text),
            Instruction::Text(&text),
            Instruction::Compare(Compare::Eq),
            Instruction::Require { code: 0 },
        ] {
            b.push(op).unwrap();
        }
    }
    let error = b.push(Instruction::Bytes).unwrap_err();
    let packet = b.finish().unwrap();
    compare::decode(&packet).unwrap();
    compare::builder_limit(&packet, error);
    let mut bad = build(&[], 1, &[Instruction::Text("abc"), key(0, 1, 0, 0)]);
    bad[19..22].copy_from_slice(&[0xe0, 0x9f, 0xbf]);
    assert!(compare::decode(&bad).is_err());
}

struct Store;
impl<'a> Reads<'a> for Store {
    type Row = u32;
    type Error = Infallible;
    fn key(&self, c: u16, _: &[Value<'a>]) -> Result<Held<Option<u32>>, Infallible> {
        Ok(Held::Yes(Some(c as u32)))
    }
    fn field(&self, _: u32, f: u32) -> Option<Value<'a>> {
        match f {
            3 => Some(Value::Text("cat")),
            5..=12 => Some(Value::Int(0)),
            _ => None,
        }
    }
}

#[test]
fn observed_slots_and_collections() {
    use Instruction::*;
    let target = |collection, slot| Set {
        collection,
        slot,
        fields: Fields::new(&[3]),
    };
    let mut code = vec![Int(7), key(0, 1, 0, 0), Int(7), key(1, 1, 1, 0)];
    for tail in [
        vec![Int(3), target(1, 1)],
        vec![
            Text("bat"),
            Text("x"),
            Set {
                collection: 1,
                slot: 1,
                fields: Fields::new(&[3, 4]),
            },
        ],
        vec![
            field(1, 3, Type::Int),
            Int(1),
            Compare(exact_operation::form::Compare::Eq),
            Require { code: 0 },
        ],
        vec![Text("bat"), target(0, 0), Text("hat"), target(1, 1)],
    ] {
        code.truncate(4);
        code.extend(tail);
        let bytes = build(&[], 1, &code);
        let form = compare::decode(&bytes).unwrap();
        let mut ev = Evaluation::new();
        let d = compare::preview(&form, &[], &Store, None, &mut ev).unwrap();
        if d.verdict == Verdict::Changed {
            compare::audit_diffs(&form, &ev, &Store);
            assert_eq!((d.changed_rows, d.changed_fields), (2, 2));
        } else {
            assert!(matches!(d.verdict, Verdict::Stored { slot: 1, .. }));
        }
    }
}

#[test]
fn refusal_order_and_footprints() {
    use exact_operation::form::{Kind, Refusal};
    use exact_operation::{CommitReceipt, DelegationDenial, DelegationPolicy, EffectCeiling};
    use Instruction::*;

    use exact_operation::ReceiptCheck;
    let packet = build(&[], 0, &[]);
    let empty = compare::decode(&packet).unwrap();
    let mut ev = Evaluation::new();
    let preview = compare::preview(&empty, &[], &Store, None, &mut ev).unwrap();
    let policy = DelegationPolicy {
        ceiling: EffectCeiling::AllowBoundedWrites,
        allowed_collections: None,
        max_changed_rows: 0,
        max_changed_fields: 0,
    };
    for flip in [0, 1] {
        let mut receipt = preview.receipt;
        receipt.0[31] ^= flip;
        let verified = compare::verify(&empty, &[], &Store, receipt, None, &mut ev).unwrap();
        let commit = compare::authorize(
            &empty, &[], &Store, &policy, Some(receipt), None, true, &mut ev,
        ).unwrap();
        if flip == 0 {
            assert_eq!(verified, ReceiptCheck::Valid(preview));
            assert_eq!(commit, Ok(preview));
        } else {
            assert_eq!(verified, ReceiptCheck::Drifted {
                actual_verdict: Verdict::Unchanged,
                actual_changed_rows: 0,
                actual_changed_fields: 0,
            });
            assert_eq!(commit, Err(DelegationDenial::ReceiptDrifted {
                actual_verdict: Verdict::Unchanged,
                actual_changed_rows: 0,
                actual_changed_fields: 0,
            }));
        }
    }
    let packet = form::raw(&[], 1, &[key(1, 0, 0, 9)]);
    assert_eq!(
        compare::decode(&packet).unwrap_err(),
        Refusal { at: Some(0), kind: Kind::Code }
    );

    // Hold the instruction count fixed while changing the number of collections.
    for repeated in [true, false] {
        let collection = |slot: u8| if repeated { 1 } else { u16::from(8 - slot) };
        let mut ops = Vec::new();
        for slot in 0..8 {
            ops.extend([Int(i64::from(slot)), key(collection(slot), 1, slot, 0)]);
        }
        let reads = build(&[], 1, &ops);
        let fp = compare::footprint(&compare::decode(&reads).unwrap());
        for slot in 0..8 {
            ops.extend([Int(9); 8]);
            ops.push(Set {
                collection: collection(slot),
                slot,
                fields: Fields::new(&[5, 6, 7, 8, 9, 10, 11, 12]),
            });
        }
        let packet = build(&[], 1, &ops);
        let form = compare::decode(&packet).unwrap();
        let writes = compare::footprint(&form);
        assert_eq!(fp.read_collections(), writes.write_collections());
        if repeated {
            assert_eq!(fp.read_collections(), &[1]);
            continue;
        }
        assert_eq!(fp.read_collections(), &[1, 2, 3, 4, 5, 6, 7, 8]);
        let policy = DelegationPolicy {
            ceiling: EffectCeiling::AllowBoundedWrites,
            allowed_collections: None,
            max_changed_rows: 0,
            max_changed_fields: 0,
        };
        let mut ev = Evaluation::new();
        let result = compare::authorize(
            &form, &[], &Store, &policy, Some(CommitReceipt([1; 32])), None, true, &mut ev,
        ).unwrap();
        assert_eq!(result, Err(DelegationDenial::ReceiptDrifted {
            actual_verdict: Verdict::Changed,
            actual_changed_rows: 8,
            actual_changed_fields: 64,
        }));
        assert_eq!(ev.changes().count(), 0);
    }
}
