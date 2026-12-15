// The same public client runs with the stock and substituted library.
// Include both the panic payload and side effects before the panic.
use exact_collection_api::*;
use exact_store_api::{Range, Refusal as StoreRefusal};
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Empty;
impl Access for Empty {
    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, StoreRefusal> {
        Ok(vec![None; keys.len()])
    }
    fn visit(
        &self,
        _: Range<'_>,
        _: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), StoreRefusal> {
        Ok(())
    }
}
fn outcome<T: std::fmt::Debug>(f: impl FnOnce() -> T) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(v) => println!("returned {v:?}"),
        Err(p) => println!(
            "panic {}",
            p.downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| p.downcast_ref::<&str>().copied())
                .unwrap()
        ),
    }
}

pub fn exercise() {
    let c = Collection {
        id: 8,
        holding: Holding::Resident,
        shape: 1,
        version: 1,
        fields: &[Field {
            number: 17,
            scalar: Scalar::Text,
            nullable: true,
            apart: APART,
        }],
        primary: &[],
        order: &[],
        prefix_len: 0,
    };
    let a = APART.unwrap();
    let d = Descriptor {
        sources: &[],
        collections: std::slice::from_ref(&c),
    };
    let body = Row {
        shape: 1,
        version: 1,
        fields: vec![Value::Text("x".into())],
    };
    let empty = Row {
        shape: 1,
        version: 1,
        fields: vec![],
    };
    let sums = (a.stored)(&c, b"abcdefg", &body, &[]).unwrap().summaries;
    for key in [
        &b"abcde"[..],
        b"abcdef",
        b"abcdefg",
        &[255; 6],
        &[0, 0, 0, 0, 1, 255],
    ] {
        outcome(|| field_key(key, 17));
        outcome(|| {
            let mut out = vec![];
            (a.keys)(&c, key, &mut out);
            out
        });
        for (row, old) in [(&body, &[][..]), (&body, &sums), (&empty, &sums)] {
            outcome(|| (a.stored)(&c, key, row, old).map(|s| s.writes));
        }
        for (local, wanted) in [(true, None), (false, Some(vec![1])), (false, Some(vec![]))] {
            outcome(|| {
                Layout::read(&d, &c, None, local)
                    .unwrap()
                    .edit(c.id, key.to_vec(), wanted, &Empty)
                    .map(|v| v.is_some())
            });
        }
    }
    for bytes in [None, Some(vec![255]), Some(b"x".to_vec())] {
        for mut row in [empty.clone(), body.clone()] {
            let mut values = vec![bytes.clone(), None].into_iter();
            outcome(|| (a.fill_row)(&c, Some((&mut row, &sums)), &mut values));
            println!("left {} {row:?}", values.len());
            for held in [None, Some((&body, &sums[..])), Some((&empty, &sums[..]))] {
                outcome(|| (a.complete)(&c, &mut row, &sums, &[bytes.clone()], held));
                println!("after {row:?}");
            }
        }
    }
    let mut m = ordered::Map::<u32, u32>::new();
    println!("{:?}", m.get_or_try_insert(&4, || Err(7)));
    println!("{:?}", m.get_or_try_insert(&4, || Ok::<_, i32>((4, 9))));
    println!("{:?}", m.get_or_try_insert(&4, || Err(8)));
    m.extend([(2, 1)]);
    let mut other: ordered::Map<_, _> = [(2, 1), (4, 9)].into_iter().collect();
    println!("{} {}", m.len(), m == other);
    other.insert(4, 7);
    println!("{} {:?}", m == other, m.remove(&2));
    m.clear();
    println!("{} {:?}", m.is_empty(), m.remove(&4));
    let mut set = ordered::Set::new();
    println!("{} {}", set.add(2), set.add(2));
    println!("{:?} {:?}", set.pop_first(), set.pop_first());
    for edit in [
        RecordEdit::Put {
            name: b"key",
            value: b"",
        },
        RecordEdit::Delete { name: b"key" },
    ] {
        match edit {
            RecordEdit::Put { name, value } => println!("{name:?} {value:?}"),
            RecordEdit::Delete { name } => println!("{name:?}"),
        }
    }
}
