#![allow(dead_code, unused_imports)]
#[cfg(not(typed))]
mod model;
#[cfg(typed)]
#[path = "typed_model/model.rs"]
mod model;
#[cfg(typed)]
mod parse;
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
use exact_diag::{ids, Action, Applicability, Diagnostic, FileEdit, Fix, Id, Severity};
use model::*;
use std::path::PathBuf;
mod cases;
mod loan;
fn put(d: &mut Vec<u8>, n: usize) {
    d.extend(u32::try_from(n).unwrap().to_le_bytes())
}
fn part(d: &mut Vec<u8>, raw: &[u8]) {
    put(d, raw.len());
    d.extend(raw)
}
// Independent stock serialization for the committed projection input.
fn append_names(d: &mut Vec<u8>, item: &Item) -> (u32,u32) {
    let first=d.len().try_into().unwrap();
    part(d,item.file.identity.as_os_str().as_encoded_bytes());
    let second=d.len().try_into().unwrap();
    part(d,item.file.written.as_bytes());
    (first,second)
}
fn append_reason(d:&mut Vec<u8>,r:&Reason) -> (u32,u32,u64,u32,u32,u32) {
    let id=d.len().try_into().unwrap();
    part(d,r.id.name.as_bytes());
    let detail=d.len().try_into().unwrap();
    part(d,r.detail.as_bytes());
    let title=d.len().try_into().unwrap();
    part(d,r.id.title.as_bytes());
    (id,detail,0,r.id.class as u32,r.id.severity as u32,title)
}
fn append_written(d:&mut Vec<u8>,w:&Written) -> (u32,u32,u64,u32,u32,u32) {
    let at=d.len().try_into().unwrap();
    part(d,w.revision.as_bytes());
    (0,at,w.bytes,0,0,0)
}
fn append_item(d: &mut Vec<u8>, words: [u32;14]) -> u32 {
    let at=d.len().try_into().unwrap();
    for word in words { d.extend(word.to_le_bytes()); }
    at
}
fn commit_items(d:&mut Vec<u8>, offsets:&[u32]) {
    let list=u32::try_from(d.len()).unwrap();
    put(d,offsets.len());
    for off in offsets { d.extend(off.to_le_bytes()); }
    d[..4].copy_from_slice(&list.to_le_bytes());
}
fn render(items: &[Item], records: &[&Diagnostic], dry: bool) -> (Vec<u8>, Vec<u8>) {
    let producer = dry.then(|| vec!["exact".to_string(), "check".into(), "file".into()]);
    let mut data = loan::Data::items(items, records);
    data.producer(&producer);
    let data = data.0;
    let mut out = vec![];
    let c = counts(items);
    for n in [c.applied, c.would_apply, c.skipped, c.failed] {
        put(&mut out, n)
    }
    let groups = rows(items);
    put(&mut out, groups.len());
    for group in groups {
        put(&mut out, group.items.len());
        for item in group.items {
            put(
                &mut out,
                items.iter().position(|i| std::ptr::eq(item, i)).unwrap(),
            );
        }
    }
    part(
        &mut out,
        &serde_json::to_vec(&result(items, records, dry)).unwrap(),
    );
    part(&mut out, text(items).as_bytes());
    let artifacts = artifacts(items);
    put(&mut out, artifacts.len());
    for a in artifacts {
        part(&mut out, a.path.as_bytes());
        part(&mut out, a.revision.as_bytes());
        out.extend(a.bytes.to_le_bytes());
    }
    let mut left = vec![];
    let remaining = without_edits(items, records);
    put(&mut left, remaining.len());
    for d in &remaining {
        put(
            &mut left,
            records.iter().position(|r| std::ptr::eq(*r, *d)).unwrap(),
        );
    }
    part(&mut out, &left);
    let mut commands = vec![];
    let ns = next(records);
    put(&mut commands, ns.len());
    for step in ns {
        part(&mut commands, step.why.as_bytes());
        put(&mut commands, step.applicability as usize);
        put(&mut commands, step.argv.len());
        for arg in step.argv {
            part(&mut commands, arg.as_bytes());
        }
    }
    part(&mut out, &commands);
    let mut ds = vec![];
    let errors = findings(items, records, &producer);
    put(&mut ds, errors.len());
    let groups = rows(items);
    let failed = groups
        .iter()
        .filter(|r| r.outcome.reason().is_some())
        .collect::<Vec<_>>();
    assert_eq!(errors.len(), failed.len() + remaining.len());
    for (index, d) in errors.iter().enumerate() {
        let mut originals = vec![];
        if index < failed.len() {
            let row = failed[index];
            let why = row.outcome.reason().unwrap();
            assert_eq!(
                (d.id.as_str(), d.class, d.severity),
                (why.id.name, why.id.class, why.id.severity)
            );
            assert_eq!(d.range, None);
            put(&mut ds, 0);
            for item in &row.items {
                originals.push(items.iter().position(|i| std::ptr::eq(*item, i)).unwrap());
            }
            put(&mut ds, originals[0]);
        } else {
            let record = remaining[index - failed.len()];
            assert_eq!(d.id, ids::FIX_UNREPAIRED.name);
            assert_eq!(d.range, record.range);
            put(&mut ds, 1);
            put(
                &mut ds,
                records
                    .iter()
                    .position(|r| std::ptr::eq(*r, record))
                    .unwrap(),
            );
        }
        for s in [
            &d.message,
            d.lost.as_ref().unwrap(),
            d.expected.as_ref().unwrap(),
            d.actual.as_ref().unwrap(),
        ] {
            part(&mut ds, s.as_bytes());
        }
        put(&mut ds, d.fixes.len());
        for (j, step) in d.fixes.iter().enumerate() {
            if index >= failed.len() && !remaining[index - failed.len()].fixes.is_empty() {
                assert_eq!(*step, remaining[index - failed.len()].fixes[j]);
                put(&mut ds, 2);
                put(&mut ds, j);
            } else if let Some(&i) = originals.iter().find(|&&i| items[i].fix == step) {
                put(&mut ds, 0);
                put(&mut ds, i);
            } else if let Action::Command { argv } = &step.action {
                put(&mut ds, 1);
                part(&mut ds, step.title.as_bytes());
                put(&mut ds, step.applicability as usize);
                put(&mut ds, argv.len());
                for arg in argv {
                    part(&mut ds, arg.as_bytes());
                }
            } else {
                panic!("unexpected inline fix")
            }
        }
    }
    part(&mut out, &ds);
    (data, out)
}
fn timing(task: &str) {
    use std::hint::black_box;
    use std::time::Instant;
    let mut ns = 0;
    let mut count = 0;
    cases::samples(|items, records| {
        let dry = count % 2 != 0;
        let producer = dry.then(|| vec!["exact".to_string(), "check".into(), "file".into()]);
        let start = Instant::now();
        match task {
            "rows" => {
                black_box(rows(black_box(items)));
            }
            "envelope" => {
                black_box(result(items, records, dry));
                black_box(text(items));
                black_box(findings(items, records, &producer));
                black_box(next(records));
                black_box(artifacts(items));
            }
            _ => unreachable!(),
        }
        ns += start.elapsed().as_nanos();
        count += 1;
    });
    println!("{ns} {count}");
}

fn main() {
    if let Some(task) = std::env::args().nth(1) {
        if task=="payloads" {
            let mut i=0;
            cases::samples(|items, records| {
                let dry=i%2!=0;
                let groups=result(items,records,dry);
                let written=artifacts(items).into_iter().map(|a| (a.path,a.revision,a.bytes)).collect::<Vec<_>>();
                println!("{}",serde_json::to_string(&(groups,written)).unwrap());
                i+=1;
            });
            return;
        }
        return timing(&task);
    }
    use std::io::Write;
    let mut all = std::io::BufWriter::new(std::fs::File::create("answers.bin").unwrap());
    let mut vectors = vec![];
    let mut seen = 0;
    cases::samples(|items, records| {
        let dry = seen % 2 != 0;
        let (input, want) = render(items, records, dry);
        all.write_all(&(want.len() as u32).to_le_bytes()).unwrap();
        all.write_all(&want).unwrap();
        for item in items {
            all.write_all(item.outcome.word().as_bytes()).unwrap();
            all.write_all(&[u8::from(item.outcome.reason().is_some())])
                .unwrap();
        }
        if seen < 36 || seen >= 4000 {
            put(&mut vectors, usize::from(dry));
            part(&mut vectors, &input);
            part(&mut vectors, &want);
        }
        #[cfg(bridge)]
        check(&input, &want, dry, seen);
        seen += 1;
    });
    assert_eq!(seen, 4007);
    std::fs::write("rows.bin", vectors).unwrap();
    println!("{seen}");
}

#[cfg(bridge)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
#[cfg(bridge)]
fn check(input: &[u8], want: &[u8], dry: bool, index: usize) {
    let mut work = vec![0; 128];
    let mut out = vec![0; want.len()];
    let n = k::xcli_fix_rows(input, dry, 0, &mut work, &mut out).unwrap();
    assert_eq!(n as usize, want.len(), "size for item list {index}");
    assert_eq!(out, want, "item list {index}");
    let n = k::xcli_fix_rows(input, dry, 0, &mut work, &mut out[..want.len() - 1]).unwrap();
    assert_eq!(n, -1);
}
