// Compile this same client against both crates, with unwind enabled.
// Every line has a stable key and either the full result or the panic payload.
use exact_layout::*;
use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn outcome(f: impl FnOnce() -> String) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(answer) => format!("ok {answer}"),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| payload.downcast_ref::<&str>().copied())
                .unwrap();
            format!("panic {msg:?}")
        }
    }
}

fn hash(list: &ChildList) -> u64 {
    let mut h = DefaultHasher::new();
    list.hash(&mut h);
    h.finish()
}

fn snapshot(list: &ChildList, source: &ChildList) -> String {
    let mut out = format!(
        "{} {} {} {} ",
        list.len(),
        list.is_empty(),
        list == source,
        hash(list)
    );
    for chunk in 0..=list.len() / 32 + 1 {
        out.push(if list.chunk_ptr_eq(source, chunk) {
            '1'
        } else {
            '0'
        });
    }
    let mut stored = 0;
    for v in list.iter() {
        write!(
            out,
            " {},{},{}",
            v.offset.x.raw(),
            v.offset.y.raw(),
            v.fragment.0
        )
        .unwrap();
        stored += 1;
    }
    write!(out, " end={:?}", list.get(stored)).unwrap();
    out
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut output = io::BufWriter::new(io::stdout().lock());
    let point = std::env::args().nth(1).as_deref() == Some("point");
    for n in 0..=130usize {
        let a = FragmentArena::default();
        let ids = [(); 3].map(|_| a.insert(Fragment::default()));
        // Past-end inline replacements can release the zero-filled spare ID.
        for id in ids {
            for _ in 0..256 {
                a.retain(id);
            }
        }
        let child = |i: usize| PlacedChild {
            offset: LayoutPoint {
                x: LayoutUnit::from_raw(1000 - i as i32),
                y: LayoutUnit::from_raw(match i % 4 {
                    0 => i32::MIN,
                    1 => i32::MAX,
                    _ => i as i32 - 66,
                }),
            },
            fragment: ids[i % 3],
        };
        let items: Vec<_> = (0..n).map(child).collect();
        let mut list = ChildList::default();
        for &item in &items {
            list.push(&a, item);
        }
        let clone = list.clone();
        let fresh = || ChildList::from(items.clone());
        let held = || {
            let mut v = ChildList::default();
            v.extend(items.iter().map(|&x| (&a, x)));
            v
        };
        let show = |v: &ChildList| snapshot(v, &list);
        let extra = child(n + 1);
        macro_rules! case {
            ($method:expr,$arg:expr,$body:expr) => {{ writeln!(output, "{} {n} {} {}", $method, $arg, outcome(|| $body)).unwrap() }};
        }
        if !point {
            case!("default", 0, show(&ChildList::default()));
            case!("len", 0, list.len().to_string());
            case!("is_empty", 0, list.is_empty().to_string());
            case!("iter", 0, show(&list));
            case!("clone", 0, show(&clone));
            case!(
                "eq",
                0,
                format!("{} {}", list == fresh(), list == ChildList::default())
            );
            case!("hash", 0, hash(&list).to_string());
            case!("debug", 0, format!("{list:?}"));
            case!("from_vec", 0, show(&fresh()));
            case!("collect", 0, show(&items.iter().copied().collect()));
            case!("extend", 0, show(&held()));
            case!("push", 0, {
                let mut v = held();
                v.push(&a, extra);
                show(&v)
            });
            case!("push_retained", 0, {
                let mut v = held();
                a.retain(extra.fragment);
                v.push_retained(&a, extra);
                show(&v)
            });
            case!("push_shared", 0, {
                let mut v = list.clone();
                v.push(&a, extra);
                show(&v)
            });
            case!("push_borrowed", 0, {
                let mut v = fresh();
                v.push(&a, extra);
                show(&v)
            });
        }
        for i in (0..=n + 34).chain([200, usize::MAX]) {
            case!("index", i, format!("{:?}", list[i]));
            if point {
                continue;
            }
            case!("get", i, format!("{:?}", list.get(i)));
            case!(
                "chunk_ptr_eq",
                i,
                format!(
                    "{} {}",
                    list.chunk_ptr_eq(&clone, i),
                    list.chunk_ptr_eq(&list, i)
                )
            );
            case!("with_hint", i, {
                let mut v = ChildList::with_hint(i);
                let empty = show(&v);
                v.extend(items.iter().map(|&x| (&a, x)));
                format!("{empty} {}", show(&v))
            });
            case!("index_mut", i, {
                let mut v = fresh();
                v[i] = extra.offset;
                show(&v)
            });
            case!("index_mut_shared", i, {
                let mut v = list.clone();
                v[i] = extra.offset;
                show(&v)
            });
            case!("replace", i, {
                let mut v = list.clone();
                v.replace(&a, i, extra);
                show(&v)
            });
            case!("replace_unique", i, {
                let mut v = fresh();
                v.replace(&a, i, extra);
                show(&v)
            });
            case!("replace_equal", i, {
                let mut v = list.clone();
                v.replace(&a, i, child(i.min(n)));
                show(&v)
            });
            for (name, dy) in [
                ("shift_y_from", 37),
                ("shift_negative", -25),
                ("shift_zero", 0),
            ] {
                case!(name, i, {
                    let mut v = list.clone();
                    v.shift_y_from(&a, i, LayoutUnit::from_raw(dy));
                    show(&v)
                });
            }
            case!("clone_prefix", i, show(&list.clone_prefix(&a, i)));
        }
        if !point {
            case!("source_after_edits", 0, show(&list));
        }
        drop((clone, list));
        if !point {
            case!("drain", 0, {
                while a.release_queue().drain(4096) != 0 {}
                "drained".into()
            });
        }
    }
    output.flush().unwrap();
}
