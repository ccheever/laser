use super::*;

pub(super) fn record(op: &str, words: &[u32], answer: &[u32]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("CP_TABS_TRACE").unwrap()).unwrap();
    let t = std::thread::current();
    writeln!(file, "[{:?},{:?},{:?},{:?}]", t.name().unwrap(), op, words, answer).unwrap();
}

impl Tree {
    pub(super) fn to_open(&self) -> Vec<String> {
        let result = self.rust_open();
        let (words, names) = bridge::view(self);
        let ids: Vec<_> = result.iter().map(|s| {
            names.iter().position(|a| a == s).unwrap() as u32 + 1
        }).collect();
        record("open", &words, &ids);
        result
    }
}

#[test]
fn seeded_trees() {
    let mut x = 137u32;
    let mut next = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x >> 16
    };
    Tree(vec![]).to_open();
    for i in 0..96 {
        let mut entries = vec![Entry::default()];
        entries[0].strings[KEY] = Some("".into());
        if i % 9 != 0 { entries[0].strings[BACK] = Some("go".into()); }
        for j in 1..=12 {
            let mut e = Entry::default();
            let p = match j {
                1 | 4 | 6 | 8 | 10 => 0,
                2 | 3 => 1,
                5 => 4,
                7 => 6,
                9 => 8,
                _ => next() as usize % j,
            };
            e.parent = Some(p);
            entries[p].kids.push(j);
            e.direct = next()%5 != 0;
            let role = match j {
                1 | 4 => "tablist",
                2 | 3 | 5 => "tab",
                6 | 8 | 10 => "tabpanel",
                _ => ["other", "tab", "tabpanel", "tablist"][(next()%4) as usize],
            };
            e.strings[ROLE] = Some(role.into());
            if role=="tabpanel" {
                e.strings[ID] = Some((next()%3).to_string());
                if next()%5 != 0 { e.waiting = Some(format!("/site/{j}")); }
            }
            if role=="tab" || next()%4==0 {
                e.strings[CONTROLS] = Some((next()%4).to_string());
                e.selected = next()%3==0;
            }
            if next()%5==0 { e.strings[KEY] = Some("".into()); }
            entries.push(e);
        }
        Tree(entries).to_open();
    }
}

pub(super) fn sites(p: &Plan, answer: &[u32]) {
    let (mut words, bytes) = bridge::plan(p);
    words.extend(bytes.into_iter().map(u32::from));
    let mut results=vec![unwrapped_panels(p) as u32];
    results.extend_from_slice(answer);
    record("scan", &words, &results);
}
