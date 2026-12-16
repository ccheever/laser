#[path = "loan.rs"]
mod loan;
use crate::parse::Reader;

fn append_names(d: &mut Vec<u8>, item: &Item) -> (u32,u32) {
    let at=d.len();
    let path=item.file.identity.as_os_str().as_encoded_bytes();
    let written=item.file.written.as_bytes();
    d.resize(at+8+path.len()+written.len(),0);
    let f=crate::bridge::library::xcli_fix_name_store(at.try_into().unwrap(),path,written,d).unwrap();
    assert!(f.end > f.identity);
    (f.identity,f.written)
}

fn append_reason(d:&mut Vec<u8>,r:&Reason) -> (u32,u32,u64,u32,u32,u32) {
    let at=d.len();
    let name=r.id.name.as_bytes();
    let text=r.detail.as_bytes();
    let title=r.id.title.as_bytes();
    d.resize(at+12+name.len()+text.len()+title.len(),0);
    let reason=crate::bridge::library::xcli_reason_store(at.try_into().unwrap(),name,text,title,
        r.id.class as u32,r.id.severity as u32,d).unwrap();
    assert_eq!(reason.end as usize,d.len());
    (reason.id,reason.detail,0,reason.category,reason.severity,reason.title)
}

fn append_written(d:&mut Vec<u8>,w:&Written) -> (u32,u32,u64,u32,u32,u32) {
    let at=d.len();
    let revision=w.revision.as_bytes();
    d.resize(at+4+revision.len(),0);
    let saved=crate::bridge::library::xcli_written_store(at.try_into().unwrap(),revision,w.bytes,d).unwrap();
    assert_eq!(saved.end as usize,d.len());
    (0,saved.revision,crate::bridge::library::xcli_written_size(saved).unwrap(),0,0,0)
}

fn append_item(d: &mut Vec<u8>, words: [u32;14]) -> u32 {
    use crate::bridge::library::{XcliFixProjection,xcli_item_append};
    let [identity,written,tag,id,detail,low,high,category,severity,title,record_id,fix_id,revision,step]=words;
    let row=XcliFixProjection{ identity,written,tag,id,detail,low,high,category,severity,title,record_id,fix_id,revision,step };
    let at=d.len().try_into().unwrap();
    d.resize(d.len()+56,0);
    assert!(xcli_item_append(&row,at,d).unwrap());
    at
}

fn commit_items(d:&mut Vec<u8>, offsets:&[u32]) {
    let at=d.len().try_into().unwrap();
    d.resize(d.len()+4+offsets.len()*4,0);
    assert!(crate::bridge::library::xcli_item_commit(offsets,at,d).unwrap());
}

// The source item slice outlives every borrowed row. K returns offsets
// into that slice and never receives a native pointer.
fn project(items: &[Item], records: &[&Diagnostic], dry: bool, query: u32) -> Vec<u8> {
    let input = loan::Data::items(items, records).0;
    invoke(&input, items.len(), dry, query)
}
fn invoke(input: &[u8], count: usize, dry: bool, query: u32) -> Vec<u8> {
    let mut work = vec![0; 5 + count * 4];
    let mut out = vec![0; 128 + 2 * input.len()];
    loop {
        let n =
            crate::bridge::library::xcli_fix_rows(input, dry, query, &mut work, &mut out).unwrap();
        if n == -1 {
            out.resize(out.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        out.truncate(usize::try_from(n).unwrap());
        return out;
    }
}

pub fn rows<'i, 'a>(items: &'i [Item<'a>]) -> Vec<Row<'i, 'a>> {
    let bytes = project(items, &[], false, 1);
    let mut r = Reader(&bytes[16..]);
    let rows = (0..r.num())
        .map(|_| {
            let members: Vec<_> = (0..r.num()).map(|_| &items[r.num()]).collect();
            let first = members[0];
            Row {
                path: &first.file.written,
                identity: &first.file.identity,
                outcome: &first.outcome,
                items: members,
            }
        })
        .collect();
    assert!(r.0.is_empty());
    rows
}

pub fn counts(items: &[Item]) -> Counts {
    let bytes = project(items, &[], false, 1);
    let mut r = Reader(&bytes);
    Counts {
        applied: r.num(),
        would_apply: r.num(),
        skipped: r.num(),
        failed: r.num(),
    }
}

pub fn artifacts(items: &[Item]) -> Vec<Artifact> {
    let bytes = project(items, &[], false, 4);
    let mut r = Reader(&bytes);
    let artifacts = (0..r.num())
        .map(|_| Artifact {
            path: r.text(),
            revision: r.text(),
            bytes: u64::from_le_bytes(r.take(8).try_into().unwrap()),
        })
        .collect();
    assert!(r.0.is_empty());
    artifacts
}

pub fn result(items: &[Item], records: &[&Diagnostic], dry_run: bool) -> Value {
    let bytes = project(items, records, dry_run, 2);
    let mut r = Reader(&bytes);
    let n = r.num();
    let value = serde_json::from_slice(r.take(n)).unwrap();
    assert!(r.0.is_empty());
    value
}

pub fn text(items: &[Item]) -> String {
    let bytes = project(items, &[], false, 3);
    let mut r = Reader(&bytes);
    let value = r.text();
    assert!(r.0.is_empty());
    value
}

fn block(bytes: &[u8]) -> Reader<'_> {
    let mut r = Reader(bytes);
    assert_eq!(r.num(), r.0.len());
    r
}

pub fn without_edits<'r>(items: &[Item], records: &[&'r Diagnostic]) -> Vec<&'r Diagnostic> {
    let data = project(items, records, false, 5);
    let mut r = block(&data);
    let v = (0..r.num()).map(|_| records[r.num()]).collect();
    assert!(r.0.is_empty());
    v
}

fn command(r: &mut Reader) -> (String, Applicability, Vec<String>) {
    let title = r.text();
    let level = match r.num() {
        0 => Applicability::MachineApplicable,
        1 => Applicability::PossiblyWrong,
        2 => Applicability::None,
        _ => unreachable!(),
    };
    (title, level, (0..r.num()).map(|_| r.text()).collect())
}

pub fn next(records: &[&Diagnostic]) -> Vec<Next> {
    let data = project(&[], records, false, 6);
    let mut r = block(&data);
    let v = (0..r.num())
        .map(|_| {
            let (why, applicability, argv) = command(&mut r);
            Next {
                argv,
                why,
                applicability,
            }
        })
        .collect();
    assert!(r.0.is_empty());
    v
}

pub fn findings(
    items: &[Item],
    records: &[&Diagnostic],
    producer: &Option<Vec<String>>,
) -> Vec<Diagnostic> {
    let mut loan = loan::Data::items(items, records);
    loan.producer(producer);
    let data = invoke(&loan.0, items.len(), false, 7);
    let mut r = block(&data);
    let v = (0..r.num())
        .map(|_| {
            let tag = r.num();
            let i = r.num();
            let (id, range) = match tag {
                0 => (items[i].outcome.reason().unwrap().id, None),
                1 => (ids::FIX_UNREPAIRED, records[i].range.clone()),
                _ => unreachable!(),
            };
            let mut d = Diagnostic::new(id, r.text())
                .lost(r.text())
                .expected(r.text())
                .actual(r.text());
            d.range = range;
            d.fixes = (0..r.num())
                .map(|_| match r.num() {
                    0 => items[r.num()].fix.clone(),
                    1 => {
                        let (title, level, argv) = command(&mut r);
                        Fix::command(title, level, argv)
                    }
                    2 => records[i].fixes[r.num()].clone(),
                    _ => unreachable!(),
                })
                .collect();
            d
        })
        .collect();
    assert!(r.0.is_empty());
    v
}

impl Outcome {
    fn class(&self, bytes: &mut [u8]) -> u64 {
        let tag = match self {
            Self::Applied(_) => 0,
            Self::WouldApply(_) => 1,
            Self::Skipped(_) => 2,
            Self::Failed(_) => 3,
        };
        crate::bridge::library::xcli_fix_class(tag, bytes)
            .unwrap()
            .try_into()
            .unwrap()
    }

    pub fn word(&self) -> &'static str {
        let mut buf = [0; 16];
        let n = self.class(&mut buf) as u32 as usize;
        ["applied", "would-apply", "skipped", "failed"]
            .into_iter()
            .find(|s| s.as_bytes() == &buf[..n])
            .unwrap()
    }

    pub fn reason(&self) -> Option<&Reason> {
        if self.class(&mut [0; 16]) >> 32 == 0 {
            return None;
        }
        match self {
            Self::Skipped(r) | Self::Failed(r) => Some(r),
            _ => unreachable!(),
        }
    }
}
