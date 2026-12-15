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
        (f == 3).then_some(Value::Text("cat"))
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
