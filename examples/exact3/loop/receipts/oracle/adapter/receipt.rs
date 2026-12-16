include!("bindings.rs");
use std::os::unix::ffi::{OsStrExt, OsStringExt};

#[derive(Default)]
struct Text(Vec<u8>);

impl Text {
    fn put(&mut self, s: &str) -> u64 {
        let pos = u32::try_from(self.0.len()).unwrap();
        self.0.extend_from_slice(s.as_bytes());
        assert!(u32::try_from(self.0.len()).is_ok());
        (pos as u64) << 32 | s.len() as u64
    }
    fn optional(&mut self, s: Option<String>) -> u64 {
        s.map_or(u64::MAX, |s| self.put(&s))
    }
    fn get(&self, word: u64) -> &str {
        let pos = (word >> 32) as usize;
        std::str::from_utf8(&self.0[pos..pos + word as u32 as usize]).unwrap()
    }
    fn words<'a>(&mut self, it: impl IntoIterator<Item = &'a str>) -> Vec<u64> {
        it.into_iter().map(|s| self.put(s)).collect()
    }
    fn project(&mut self, id: &str, k: &Key) -> Vec<u64> {
        self.words([id, &k.gate_version, &k.command, &k.tools, &k.budget, &k.inputs])
    }
}

fn port_component(value: &str) -> String {
    let mut dst = vec![0; 64];
    let mut scratch = vec![0; 8 + value.len()];
    let n = ffi::lo_receipts_component(value.as_bytes(), &mut scratch, &mut dst).unwrap();
    assert_eq!(n as usize, scratch.len());
    String::from_utf8(dst).unwrap()
}

fn port_key(command: &str, tools: &str, budget: u64, parts: &[String]) -> Key {
    let mut text = Text::default();
    let source = text.words([command, tools].into_iter().chain(parts.iter().map(String::as_str)));
    let mut spans = vec![0; source.len() + 2];
    let mut data = vec![0; text.0.len() + 35];
    let mut work = vec![0; data.len() + spans.len() * 8];
    let mut hex = [0; 384];
    let need = ffi::lo_receipts_key(budget, &source, &text.0, &mut spans, &mut data, &mut work, &mut hex).unwrap();
    assert!(need <= work.len() as u64);
    let mut fields = hex.chunks_exact(64).map(|s| std::str::from_utf8(s).unwrap().to_owned());
    Key {
        hash: fields.next().unwrap(), gate_version: fields.next().unwrap(),
        command: fields.next().unwrap(), tools: fields.next().unwrap(),
        budget: fields.next().unwrap(), inputs: fields.next().unwrap(),
    }
}

fn port_match<'a>(id: &str, k: &Key, rows: impl Iterator<Item = (&'a str, &'a Key)>) -> u64 {
    let mut text = Text::default();
    let mut keys = text.project(id, k);
    for (id, old) in rows {
        keys.extend(text.project(id, old));
    }
    let v = ffi::lo_receipts_rerun(&keys, &text.0).unwrap();
    assert_eq!(v >> 63, 0);
    v
}

fn port_rerun(prior: Option<&Qualification>, unit: &Unit, integrated: &Key, tools: &[String]) -> crate::gate::Rerun {
    let rows = prior.into_iter().flat_map(|q| &q.keys).map(|(id, k)| (id.as_str(), k));
    let v = port_match(&unit.id, integrated, rows.clone());
    let qualified = (v >> 32).checked_sub(1).map(|i| rows.clone().nth(i as usize).unwrap().1.clone());
    let mut reason = vec![0; 100];
    let n = ffi::lo_receipts_reason(v as u32, &mut reason).unwrap();
    reason.truncate(n as usize);
    crate::gate::Rerun {
        unit: unit.id.clone(), qualified, integrated: integrated.clone(), causes: vec![],
        reason: String::from_utf8(reason).unwrap(),
        changed_tools: if v & 4 != 0 { tools.to_vec() } else { vec![] },
    }
}

fn port_tools(prior: &ToolDigests, current: &ToolDigests) -> Vec<String> {
    let mut text = Text::default();
    let mut map = |rows: &ToolDigests| text.words(rows.iter().flat_map(|(k,v)| [k.as_str(),v.as_str()]));
    let a = map(prior);
    let b = map(current);
    let mut names = vec![0; prior.len()+current.len()];
    let n = ffi::lo_receipts_changed_tools(&a, &b, &text.0, &mut names).unwrap();
    names[..n as usize].iter().map(|&s| text.get(s).to_owned()).collect()
}

fn port_path(cache: &Path, revision: &str) -> PathBuf {
    let cache = cache.as_os_str().as_bytes();
    let mut bytes = vec![0; cache.len()+revision.len()+32];
    let n = ffi::lo_receipts_qualification_path(cache, revision.as_bytes(), &mut bytes).unwrap();
    assert!(n <= bytes.len() as u64);
    bytes.truncate(n as usize);
    std::ffi::OsString::from_vec(bytes).into()
}

fn port_cargo(command: &str) -> Vec<&str> {
    let mut names = vec![0; command.len()];
    let n = ffi::lo_receipts_cargo(command.as_bytes(), &mut names).unwrap();
    names[..n as usize].iter().map(|&word| {
        let p = (word >> 32) as usize;
        &command[p..p+word as u32 as usize]
    }).collect()
}

fn port_reads(unit: &Unit, path: &str, paths: &[&String], owner: bool, common: bool, ignored: bool, fingerprint: bool) -> bool {
    let mut text = Text::default();
    let words = text.words(paths.iter().map(|p| p.as_str()));
    let flags = [file_unit(path).is_some(), crate::hourly::timings::is_data(path), unit.whole_tables,
                 unit.source.as_deref() == Some(path), owner, common, ignored, fingerprint];
    let mask = flags.iter().enumerate().fold(0, |m, (i, b)| m | (*b as u32) << i);
    let hit = ffi::lo_receipts_reads(path.as_bytes(), mask, unit.paths.len() as u32, &words, &text.0).unwrap();
    assert!(hit<2);
    hit == 1
}

fn port_controls(inputs: &Inputs, units: &Units) -> BTreeMap<String,Vec<bool>> {
    let (catalog, _, _) = lo_report_catalog(units);
    let mut text = Text::default();
    let mut entries = Vec::new();
    for (path, e) in &inputs.entries {
        if !partial(path) { continue; }
        entries.extend(text.words([path.as_str(), &e[0], &e[1], &e[4], &e[5]]));
        for unit in &units.units {
            for pair in [&e[..2], &e[4..]] {
                entries.push(text.optional(inputs.reading(units, unit, path, pair, &|_| false)));
            }
        }
    }
    let mut flags = vec![0; units.units.len()];
    let mut dst = vec![0; entries.len()+2];
    let n = ffi::lo_receipts_changed_readers(&catalog,&entries,&text.0,&mut flags,&mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    let count = dst[0] as usize;
    let width = dst[1] as usize;
    (0..count).map(|i| {
        let at = 2+count+i*width.div_ceil(64);
        let hits = (0..width).map(|j| dst[at+j/64] & (1 << (j%64)) != 0).collect();
        (text.get(dst[i+2]).to_owned(), hits)
    }).collect()
}
