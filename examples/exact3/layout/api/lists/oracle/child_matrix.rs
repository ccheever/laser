// Compile this same client against both crates, with unwind enabled.
// Every line has a stable key, the full result or the panic payload, and
// the outcome and step count of draining both arenas' release queues
// after the case. Lists are built in arena `a`; arena `b` holds the same
// fragment ids and receives lists installed in a second arena. Each
// length ends with the exact reference count of each child in each arena.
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

fn drain(a: &FragmentArena) -> String {
    outcome(|| {
        let mut steps = 0;
        loop {
            let n = a.release_queue().drain(4096);
            if n == 0 {
                return steps.to_string();
            }
            steps += n;
        }
    })
}

fn hash(list: &ChildList) -> u64 {
    let mut h = DefaultHasher::new();
    list.hash(&mut h);
    h.finish()
}

fn snapshot(list: &ChildList, source: &ChildList) -> String {
    // The adapter's internal chunk views must agree with what this line shows.
    #[cfg(lists_adapter)]
    assert!(lists_chunk_views_agree(list) && lists_chunk_views_agree(source));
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
    // A list past its stored children formats them by position.
    if stored != list.len() {
        write!(out, " {list:?}").unwrap();
    }
    out
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut output = io::BufWriter::new(io::stdout().lock());
    let point = std::env::args().nth(1).as_deref() == Some("point");
    // A sample keeps each chunk boundary and the ends of every sweep. Its
    // lines must appear, in order, in the full run; its ABI calls become
    // the trace that K replays (oracle/abi_trace.py).
    let mode = std::env::args().nth(1);
    let sample = matches!(mode.as_deref(), Some("sample" | "sample-debug"));
    let lengths: &[usize] = if mode.as_deref() == Some("sample") {
        &[0, 1, 4, 5, 32, 33, 65, 97]
    } else {
        &[3, 33, 65]
    };
    let near = |i: usize, n: usize| {
        !sample
            || i % 32 == 0
            || [33, usize::MAX].contains(&i)
            || i + 1 == n
            || i == n
            || i == n + 1
    };
    for n in 0..=130usize {
        if sample && !lengths.contains(&n) {
            continue;
        }
        let a = FragmentArena::default();
        let b = FragmentArena::default();
        let ids = [(); 3].map(|_| a.insert(Fragment::default()));
        assert_eq!(ids, [(); 3].map(|_| b.insert(Fragment::default())));
        // Past-end inline replacements can release the zero-filled spare ID.
        for id in ids {
            for _ in 0..256 {
                a.retain(id);
                b.retain(id);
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
            ($method:expr,$arg:expr,$body:expr) => {{
                let result = outcome(|| $body).replace('\\', "\\\\").replace('\n', "\\n");
                writeln!(output, "{} {n} {} {} | {} {}", $method, $arg, result, drain(&a), drain(&b)).unwrap()
            }};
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
            case!("pretty", 0, format!("{list:#?}"));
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
            // A writer in a second arena (Rust debug refuses it), a list
            // held in that arena first, and publication in each arena.
            case!("push_foreign", 0, {
                let mut v = held();
                v.push(&b, extra);
                show(&v)
            });
            case!("push_shared_foreign", 0, {
                let mut v = list.clone();
                v.push(&b, extra);
                show(&v)
            });
            case!("hold_foreign_push", 0, {
                let mut v = list.clone();
                v.shift_y_from(&b, 0, LayoutUnit::from_raw(3));
                v.push(&b, extra);
                format!("{} {}", show(&v), v.chunk_ptr_eq(&list, 0))
            });
            // A reader shares the published directory until the release
            // has taken its first chunk, so the cursor becomes the sole
            // owner of a directory that still has links.
            case!("publish_reader", 0, {
                let src = fresh();
                let mut f = Fragment::default();
                f.children = src.clone();
                let id = a.insert(f);
                a.release(id);
                // The fragment, its space, then the first chunk.
                let first = a.release_queue().drain(3);
                drop(src);
                first.to_string()
            });
            for (name, arena) in [("publish", &a), ("publish_foreign", &b)] {
                case!(name, 0, {
                    let mut f = Fragment::default();
                    f.children = list.clone();
                    let id = arena.insert(f);
                    let shown = arena.with(id, |f| show(&f.children));
                    arena.release(id);
                    shown
                });
            }
        }
        for i in (0..=n + 34).chain([200, usize::MAX]) {
            if !near(i, n) {
                continue;
            }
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
            case!("prefix_foreign", i, show(&list.clone_prefix(&b, i)));
            case!("replace_foreign", i, {
                let mut v = list.clone();
                v.replace(&b, i, extra);
                show(&v)
            });
            case!("shift_foreign", i, {
                let mut v = list.clone();
                v.shift_y_from(&b, i, LayoutUnit::from_raw(-9));
                show(&v)
            });
            // A prefix past the end can report more children than it
            // stores. Every method then runs on that list too.
            let Ok(p) = catch_unwind(AssertUnwindSafe(|| list.clone_prefix(&a, i))) else {
                drain(&a);
                continue;
            };
            let stored = p.iter().count();
            if stored == p.len() {
                drop(p);
                drain(&a);
                continue;
            }
            case!("gap_publish", i, {
                let mut f = Fragment::default();
                f.children = p.clone_prefix(&b, p.len());
                let id = b.insert(f);
                let shown = b.with(id, |f| format!("{} {:?}", show(&f.children), f.children));
                b.release(id);
                shown
            });
            let pshow = |v: &ChildList| snapshot(v, &p);
            let m = p.len();
            case!("gap_state", i, format!("{} {stored} {:?} {:#?} {}", pshow(&p), p, p.clone(), p == p.clone()));
            case!("gap_eq", i, format!("{} {} {}", p == list, list == p, p == p.clone_prefix(&a, m)));
            for (name, count) in [("gap_push", 1), ("gap_push_chunk", 33), ("gap_push_two", 70)] {
                case!(name, i, {
                    let mut v = p.clone_prefix(&a, m);
                    for k in 0..count {
                        v.push(&a, child(k));
                    }
                    format!("{} {}", pshow(&v), hash(&v))
                });
            }
            case!("gap_clone_push", i, {
                let mut v = p.clone();
                v.push(&a, extra);
                pshow(&v)
            });
            for j in (0..=m + 34).chain([200, usize::MAX]) {
                if !near(j, m) {
                    continue;
                }
                let key = format!("{i}:{j}");
                case!("gap_get", key, format!("{:?}", p.get(j)));
                case!("gap_index", key, format!("{:?}", p[j]));
                case!("gap_chunk_ptr_eq", key, p.chunk_ptr_eq(&list, j).to_string());
                case!("gap_index_mut", key, {
                    let mut v = p.clone_prefix(&a, m);
                    v[j] = extra.offset;
                    pshow(&v)
                });
                case!("gap_replace", key, {
                    let mut v = p.clone_prefix(&a, m);
                    v.replace(&a, j, extra);
                    pshow(&v)
                });
                case!("gap_replace_shared", key, {
                    let mut v = p.clone();
                    v.replace(&a, j, extra);
                    pshow(&v)
                });
                case!("gap_shift", key, {
                    let mut v = p.clone_prefix(&a, m);
                    v.shift_y_from(&a, j, LayoutUnit::from_raw(41));
                    pshow(&v)
                });
                case!("gap_prefix", key, pshow(&p.clone_prefix(&a, j)));
                case!("gap_prefix_foreign", key, pshow(&p.clone_prefix(&b, j)));
            }
            drop(p);
            case!("gap_drop", i, String::new());
        }
        if !point {
            case!("source_after_edits", 0, show(&list));
        }
        // With every copy gone the source owns its chunks alone again.
        drop(clone);
        drain(&a);
        let mut list = list;
        if !point {
            case!("own_write", 0, {
                for k in 0..n.max(1) {
                    list[k] = extra.offset;
                }
                list.push(&a, extra);
                snapshot(&list, &list)
            });
        }
        drop(list);
        // A sample skips cases whose leaks the final count would include.
        if !point && !sample {
            case!("drain", 0, {
                // Exact references: release each child until its arena
                // removes it.
                let mut counts = Vec::new();
                for arena in [&a, &b] {
                    for id in ids {
                        let mut refs = 0;
                        while arena.contains(id) && refs < 100_000 {
                            arena.release(id);
                            while arena.release_queue().drain(4096) != 0 {}
                            refs += 1;
                        }
                        counts.push(refs);
                    }
                    counts.push(arena.fragment_count());
                }
                format!("{counts:?}")
            });
        }
    }
    output.flush().unwrap();
}
