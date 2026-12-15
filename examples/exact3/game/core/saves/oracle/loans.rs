// Independent comparisons for typed adapter loans. The game tests check
// the corresponding public results through the actual integrated driver.
use super::{k, Rng};
fn names(r: &mut Rng) -> (Vec<&'static str>, Vec<k::GcSavesName>, Vec<u8>) {
    let labels = ["", "a", "ab", "b", "é", "a\0", "a\n", "😀"];
    let mut keys = vec![];
    let mut bytes = vec![];
    let mut spans = vec![];
    for _ in 0..r.pick(8) {
        let s = labels[r.pick(labels.len() as u32) as usize];
        keys.push(s);
        spans.push(k::GcSavesName { first: bytes.len() as u32, count: s.len() as u32 });
        bytes.extend(s.as_bytes());
    }
    (keys, spans, bytes)
}

pub fn compare() {
    let mut r = Rng(super::SEED + 2);
    let mut bound = 0;
    let mut allowed = 0;
    let mut trials = 0;
    for _ in 0..1_000_000 {
        let seed = r.0;
        let (saved, a, keys) = names(&mut r);
        let (hooks, b, labels) = names(&mut r);
        let mut slots = vec![u32::MAX; hooks.len()];
        let first = saved.iter().position(|name| !hooks.contains(name)).unwrap_or(saved.len());
        let index = k::gc_saves_bind(&a, &keys, &b, &labels, &mut slots).unwrap() as usize;
        assert_eq!(first, index, "seed={seed} {saved:?} {hooks:?}");
        if index == saved.len() {
            for (slot, key) in slots.iter().zip(&hooks) {
                let found = saved.iter().position(|s| s == key).unwrap_or(saved.len());
                assert_eq!(*slot as usize, found, "seed={seed} {saved:?} {hooks:?}");
            }
            bound += 1;
        }
        let rows: Vec<_> = (0..r.pick(8)).map(|_| k::GcSavesInitialiser {
            id: u64::from(r.pick(4)), supplied: r.pick(2),
        }).collect();
        let id = u64::from(r.pick(4));
        let current = r.next();
        let old = if r.pick(2)==0 { current } else { r.next() };
        let skip = r.pick(2)==0;
        let continued = r.pick(2)==0;
        let ok = current==old || skip || (continued && rows.iter().any(|v| v.id==id && v.supplied==0));
        assert_eq!(k::gc_saves_content_digest(old,current,id,skip,continued,&rows).unwrap(), ok, "seed={seed}");
        allowed += u32::from(ok);
        trials += 1;
    }
    for (name, count) in [("bindings", bound), ("content_digest", allowed)] {
        println!("{name} {trials} {count} {}", trials-count);
    }
}
