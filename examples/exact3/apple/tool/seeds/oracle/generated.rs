// The reference registry methods here are the original Rust module.
// The phase-zero oracle uses Rust Path before any filesystem effect.
use super::*;
use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn word(&mut self) -> &'static str {
        let items = [
            "",
            "a",
            "aa",
            "aba",
            "\0",
            "\t",
            "\r\n",
            "\u{7f}",
            "🧩",
            "\u{301}",
            "\u{200d}",
            "β",
            "\"\\",
            "s",
            "\u{feff}",
            " ",
            "é",
            "e\u{301}",
            "\u{ad}",
            "ß",
            "\u{10ffff}",
        ];
        items[self.below(items.len())]
    }
    fn phrase(&mut self, n: usize) -> String {
        (0..self.below(n + 1)).map(|_| self.word()).collect()
    }
}

fn paths(r: &mut Rng, files: &std::collections::BTreeSet<&str>, i: usize) -> [usize; 3] {
    let parts = [
        "apple",
        "swift",
        "Head.swift",
        "Style.swift",
        ".",
        "..",
        "",
        "Apple",
        "x",
        "ÿ",
        "swift.",
        "Nope.swift",
    ];
    let mut raw = Vec::new();
    if r.below(2) == 0 {
        raw.push(b'/');
    }
    for j in 0..1 + r.below(6) {
        if j > 0 {
            raw.push(b'/');
        }
        raw.extend_from_slice(parts[r.below(parts.len())].as_bytes());
    }
    if i % 17 == 0 {
        raw.extend_from_slice(b"/apple//./swift/Head.swift");
    }
    if r.below(2) == 0 {
        raw.push(b'/');
    }
    if i % 9 == 0 {
        raw.push(i as u8);
    }
    let path = Path::new(OsStr::from_bytes(&raw));
    let registered = path
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|s| files.contains(s));
    let parent = path.parent();
    let apple = parent.and_then(Path::file_name) == Some(OsStr::new("swift"))
        && parent.and_then(Path::parent).and_then(Path::file_name) == Some(OsStr::new("apple"));
    let dev = i % 4 != 0;
    let mut opens = [0; 3];
    for (mode, open) in [registered, registered && apple, dev && registered && apple]
        .into_iter()
        .enumerate()
    {
        let mut job = [0; 24];
        job[7] = 1;
        let op = match mode {
            0 => k::ffi::at_stage_file(&raw, b"", &[], b"", false, &[], &mut job, &mut [], &mut []),
            1 => k::ffi::at_stage_sources(
                &raw,
                b"",
                &[],
                b"",
                false,
                &[],
                &mut job,
                &mut [],
                &mut [],
            ),
            _ => k::ffi::at_stage_development_sources(
                dev,
                &raw,
                b"",
                &[],
                &[],
                &mut job,
                &mut [],
                &mut [],
            ),
        }
        .unwrap();
        let consumed = u64::from(!open && (mode != 2 || dev));
        assert_eq!(
            (op, job[6], job[7], job[8]),
            (if open { 2 } else { 0 }, consumed, 1 - consumed, 0),
            "{i} {mode} {raw:?}"
        );
        if open {
            assert_eq!(
                (job[13], job[15], job[16]),
                (0, raw.len() as u64, 0),
                "{i} {mode} {raw:?}"
            );
            opens[mode] = 1;
        }
    }
    opens
}

pub fn run() {
    let mut r = Rng(0x123456789abcdef);
    let pinned = registry();
    let names = pinned.files();
    let files = ["", "z", "β", "a\0", "é", "e\u{301}", "A", "Head.swift"];
    let mut buf = vec![0; 4096];
    let mut total = 0usize;
    let mut refusals = 0;
    let mut opens = [0; 3];
    let mut histogram = [0; 5];
    for i in 0..1_000_000 {
        let mut reg = SeedRegistry {
            schema_version: i as u32,
            retired_seeds: (0..r.below(4)).map(|_| r.word().into()).collect(),
            patches: vec![],
        };
        let mut file = files[r.below(files.len())];
        let mut src = r.phrase(8);
        let mut only = r.below(2) == 1;
        let pick = if !reg.retired_seeds.is_empty() && r.below(2) == 0 {
            reg.retired_seeds[0].clone()
        } else {
            r.word().to_owned()
        };
        for _ in 0..r.below(5) {
            reg.patches.push(SeedPatch {
                file: if r.below(2) == 0 {
                    file
                } else {
                    files[r.below(files.len())]
                }
                .to_owned(),
                seeds: (0..r.below(3)).map(|_| r.word().into()).collect(),
                infrastructure: r.below(2) == 1,
                find: r.phrase(2),
                replace: r.phrase(2),
            });
        }
        // Periodic, near-periodic and random needles, including both sides of the cutover.
        if i % 5 == 0 {
            only = false;
            let n = 1 + r.below(128);
            let alphabet = 1 + r.below(4);
            let needle: String = (0..n)
                .map(|_| (b'a' + r.below(alphabet) as u8) as char)
                .collect();
            let noise: String = (0..r.below(160))
                .map(|_| (b'a' + r.below(alphabet) as u8) as char)
                .collect();
            src = format!("{}{}{}", noise, needle.repeat(r.below(4)), noise);
            file = "z";
            reg.patches = vec![SeedPatch {
                file: file.into(),
                seeds: vec![],
                infrastructure: false,
                find: needle,
                replace: "🧩".into(),
            }];
        }
        histogram[reg.patches.len()] += 1;
        let data = wire::wire(&reg).unwrap();
        let select = if only {
            SeedSelection::Only(&pick)
        } else {
            SeedSelection::All
        };
        let answer = reg.apply_to_source(file, &src, select);
        let paged=crate::wide::apply(&reg,file,src.as_bytes(),select,4+i%19);
        assert_eq!(paged,answer,"{i} {reg:?} {file:?} {src:?} {select:?}");
        let failed = answer.is_err();
        let expected = answer.unwrap_or_else(|e| e.to_string());
        refusals += usize::from(failed);
        let n = k::ffi::at_seed_registry_apply_to_source(
            &data,
            file.as_bytes(),
            src.as_bytes(),
            pick.as_bytes(),
            only,
            &mut buf,
        )
        .unwrap();
        assert_eq!(
            n,
            expected.len() as i64 + ((failed as i64) << 32),
            "{i} {reg:?} {src:?} {select:?} {file:?}"
        );
        assert_eq!(
            &buf[..expected.len()],
            expected.as_bytes(),
            "{i} {reg:?} {src:?} {select:?} {file:?}"
        );
        assert_eq!(
            k::ffi::at_seed_registry_contains_seed(&data, pick.as_bytes()).unwrap(),
            reg.contains_seed(&pick),
            "{i} {reg:?} {pick:?}"
        );
        let mut ids = [0; 4];
        let count = k::ffi::at_seed_registry_files(&data, &mut ids[..reg.patches.len()]).unwrap();
        let sorted = reg.files();
        assert_eq!(
            crate::names::paged(None, reg.patches.len(), |i| &reg.patches[i].file, 1 + i % 5).1,
            sorted,
            "{i} {reg:?}"
        );
        assert_eq!(
            crate::names::paged(
                Some(&pick),
                reg.retired_seeds.len(),
                |i| &reg.retired_seeds[i],
                1 + i % 5
            )
            .0,
            reg.contains_seed(&pick),
            "{i} {reg:?} {pick:?}"
        );
        assert_eq!(count, sorted.len() as i64, "{i} {reg:?}");
        for (id, want) in ids.iter().zip(sorted) {
            let pos = *id as usize;
            let len = u32::from_le_bytes(data[pos..pos + 4].try_into().unwrap()) as usize;
            assert_eq!(
                &data[pos + 4..pos + 4 + len],
                want.as_bytes(),
                "{i} {reg:?}"
            );
        }
        let got = paths(&mut r, &names, i);
        for j in 0..3 {
            opens[j] += got[j];
        }
        total += 1;
    }
    println!(
        "{}",
        serde_json::json!({"cases":total,"paged_apply":total,"refusals":refusals,"patch_counts":histogram,"phase_zero_paths_per_entry":total,"opens":opens})
    );
}
