// Rust owns ABI storage, conversion to the original return types, and
// execution of one requested std::fs operation per suspension.
use crate::Result;
use std::{collections::BTreeMap, fs, os::unix::ffi::OsStrExt, path::Path};
mod k {
    include!(concat!(env!("SYMBOL_WORK"), "/abi/symbols.rs"));
}
include!(concat!(env!("SYMBOL_WORK"), "/constants.inc"));
pub type Ledger = BTreeMap<String, u64>;

fn call(f: impl Fn(&mut [u8]) -> std::result::Result<i64, k::LaserError>) -> Vec<u8> {
    let mut bytes = vec![0; 256];
    let mut n = f(&mut bytes).expect("K ledger");
    if n < 0 {
        assert!(-n <= u32::MAX as i64, "invalid ledger job");
        bytes.resize((-n) as usize, 0);
        n = f(&mut bytes).expect("K ledger retry");
        assert_eq!(n, bytes.len() as i64);
    }
    bytes.truncate(n as usize);
    bytes
}
fn string(buf: &mut Vec<u8>, s: &[u8]) {
    buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    buf.extend(s);
}
fn rows(m: &Ledger) -> Vec<u8> {
    let mut buf = vec![];
    for (name, n) in m {
        string(&mut buf, name.as_bytes());
        buf.extend(n.to_le_bytes());
    }
    buf
}
struct Input<'a>(&'a [u8]);
impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (v, rest) = self.0.split_at(n);
        self.0 = rest;
        v
    }
    fn byte(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn index(&mut self) -> usize {
        u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize
    }
    fn word(&mut self) -> u64 {
        u64::from_le_bytes(self.take(8).try_into().unwrap())
    }
    fn text(&mut self) -> &'a str {
        let n = self.index();
        std::str::from_utf8(self.take(n)).unwrap()
    }
    fn label(&mut self) -> &'static str {
        let s = self.text();
        FORBIDDEN
            .iter()
            .flat_map(|(g, keys)| std::iter::once(*g).chain(keys.iter().copied()))
            .find(|v| *v == s)
            .unwrap()
    }
    fn ledger(&mut self) -> Ledger {
        let mut value = Ledger::new();
        while !self.0.is_empty() {
            let name = self.text();
            value.insert(name.into(), self.word());
        }
        value
    }
    fn list(&mut self) -> Vec<String> {
        let mut v = vec![];
        while !self.0.is_empty() {
            v.push(self.text().into());
        }
        v
    }
}
fn answer(v: &[u8]) -> Result<Input<'_>> {
    match v[0] {
        0 => Ok(Input(&v[1..])),
        1 => Err(std::str::from_utf8(&v[1..]).unwrap().to_owned().into()),
        _ => panic!("unfinished ledger job"),
    }
}

pub fn rust_crate(name: &str) -> Option<&str> {
    let span = k::at_ledger_rust_crate(name.as_bytes()).unwrap();
    let start = (span >> 32) as usize;
    (span != 0).then(|| &name[start..start + span as u32 as usize])
}
#[cfg(test)]
fn group(name: &str, object: &str) -> String {
    let mut s = vec![];
    string(&mut s, name.as_bytes());
    s.extend(object.as_bytes());
    String::from_utf8(call(|dst| k::at_ledger_group(&s, dst))).unwrap()
}
pub fn of_link_map(map: &[u8], total: u64) -> Result<Ledger> {
    let result = call(|dst| k::at_ledger_of_link_map(map, total, dst));
    Ok(answer(&result)?.ledger())
}
pub fn live_symbols(map: &[u8]) -> Result<Vec<&[u8]>> {
    let result = call(|dst| k::at_ledger_live_symbols(map, dst));
    let mut input = answer(&result)?;
    let mut names = vec![];
    while !input.0.is_empty() {
        let at = input.index();
        let n = input.index();
        names.push(&map[at..at + n]);
    }
    Ok(names)
}
pub fn components(m: &Ledger) -> Ledger {
    let data = rows(m);
    Input(&call(|dst| k::at_ledger_components(&data, dst))).ledger()
}
pub fn executable_bytes(m: &Ledger) -> u64 {
    let data = rows(m);
    Input(&call(|dst| k::at_ledger_executable_bytes(&data, dst))).word()
}
pub fn check(app: &str, m: &Ledger, r: &Ledger, exe: u64, bundle: u64) -> Vec<String> {
    let mut data = vec![];
    string(&mut data, app.as_bytes());
    string(&mut data, &rows(m));
    data.extend(rows(r));
    Input(&call(|dst| k::at_ledger_check(&data, exe, bundle, dst))).list()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub group: &'static str,
    pub name: &'static str,
    pub owned: u64,
    pub inlined: u64,
    pub named: u64,
}
#[derive(Default, Debug, PartialEq)]
pub struct Forbidden {
    pub objects: Vec<String>,
    pub crates: Vec<Held>,
    pub sentinels: Vec<String>,
    pub unread: Option<(usize, u64, String)>,
}
pub fn forbidden(map: &[u8]) -> Forbidden {
    let data = call(|dst| k::at_ledger_forbidden(map, dst));
    let mut src = Input(&data);
    let mut f = Forbidden::default();
    while !src.0.is_empty() {
        match src.byte() {
            1 => f.objects.push(src.text().into()),
            2 => f.crates.push(Held {
                group: src.label(),
                name: src.label(),
                owned: src.word(),
                inlined: src.word(),
                named: src.word(),
            }),
            3 => f.sentinels.push(src.text().into()),
            4 => f.unread = Some((src.word() as usize, src.word(), src.text().into())),
            _ => panic!("invalid K report"),
        }
    }
    f
}
impl Forbidden {
    fn render(&self, mode: u32) -> Vec<u8> {
        let mut row = vec![];
        for s in &self.objects {
            row.push(1);
            string(&mut row, s.as_bytes());
        }
        for c in &self.crates {
            row.push(2);
            string(&mut row, c.group.as_bytes());
            string(&mut row, c.name.as_bytes());
            for n in [c.owned, c.inlined, c.named] {
                row.extend(n.to_le_bytes());
            }
        }
        for s in &self.sentinels {
            row.push(3);
            string(&mut row, s.as_bytes());
        }
        if let Some((count, n, s)) = &self.unread {
            row.push(4);
            row.extend((*count as u64).to_le_bytes());
            row.extend(n.to_le_bytes());
            string(&mut row, s.as_bytes());
        }
        call(|dst| k::at_ledger_render(&row, mode, dst))
    }
    pub fn findings(&self) -> Vec<String> {
        Input(&self.render(0)).list()
    }
    pub fn copied_engine_findings(&self) -> Vec<String> {
        Input(&self.render(1)).list()
    }
    pub fn named_only(&self) -> Vec<String> {
        Input(&self.render(2)).list()
    }
    pub fn table(&self) -> String {
        String::from_utf8(self.render(3)).unwrap()
    }
}

fn drive(mut next: impl FnMut(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let mut log = vec![];
    let mut dirs: Vec<Option<fs::ReadDir>> = vec![];
    loop {
        let msg = next(&log);
        if msg[0] != 2 {
            assert!(dirs.iter().all(Option::is_none));
            return msg;
        }
        let mut r = Input(&msg[1..]);
        let generation = r.word();
        let sequence = r.word();
        let op = r.word();
        let handle = r.word();
        let offset = r.word() as usize;
        assert_eq!(r.word(), 0);
        let n = r.word() as usize;
        let flags = r.word();
        let path = Path::new(std::ffi::OsStr::from_bytes(&msg[offset..offset + n]));
        let result = match op {
            8 => fs::read(path).map(|x| (x.len() as u64, x)),
            4 => fs::metadata(path).map(|m| {
                (
                    if flags == 1 {
                        m.is_dir() as u64
                    } else {
                        m.len()
                    },
                    vec![],
                )
            }),
            2 => fs::read_dir(path).map(|dir| {
                let h = dirs.len();
                dirs.push(Some(dir));
                (h as u64, vec![])
            }),
            12 => match dirs[handle as usize].as_mut().unwrap().next() {
                Some(item) => item.map(|e| (1, e.file_name().as_bytes().to_vec())),
                None => Ok((0, vec![])),
            },
            3 => {
                drop(dirs[handle as usize].take().unwrap());
                Ok((0, vec![]))
            }
            _ => panic!("unknown effect"),
        };
        let (value, error, data) = match result {
            Ok((value, bytes)) => (value, 0, bytes),
            Err(e) => (
                u64::MAX,
                e.raw_os_error().unwrap_or(-1) as u64,
                e.to_string().into_bytes(),
            ),
        };
        for word in [
            generation,
            sequence,
            op,
            handle,
            value,
            error,
            log.len() as u64 + 64,
            data.len() as u64,
        ] {
            log.extend(word.to_le_bytes());
        }
        log.extend(data);
    }
}
pub fn of_bundle(map: &Path, bundle: &Path, executable: &Path) -> Result<Ledger> {
    let mut data = vec![];
    string(&mut data, map.as_os_str().as_bytes());
    string(&mut data, bundle.as_os_str().as_bytes());
    data.extend(executable.as_os_str().as_bytes());
    let result = drive(|log| call(|dst| k::at_ledger_bundle(&data, log, 1, dst)));
    Ok(answer(&result)?.ledger())
}
pub fn product_link_map(product: &crate::build::Product) -> Result<Vec<u8>> {
    let data = product.bundle.as_os_str().as_bytes();
    let result = drive(|log| call(|dst| k::at_ledger_product_link_map(data, log, 1, dst)));
    Ok(answer(&result)?.0.to_vec())
}
#[cfg(test)]
#[path = "ledger_tests.rs"]
mod tests;
