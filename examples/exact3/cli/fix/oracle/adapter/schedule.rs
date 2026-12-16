use crate::{bridge::library as k, parse::Reader};
use std::os::unix::ffi::OsStrExt;

// Path bytes are borrowed from OS values. Only canonicalize can touch
// the filesystem. K joins the operands and handles an unsuccessful lookup.
fn identity(cwd: &Path, written: &str) -> PathBuf {
    let cwd = cwd.as_os_str().as_bytes();
    let mut joined = vec![0; cwd.len() + written.len() + 1];
    let mut dst = vec![0; joined.len()];
    let mut invoke = |reply, resolved: &[u8]| {
        dst.resize(joined.len().max(resolved.len()), 0);
        let n = k::xcli_fix_identity(
            cwd,
            written.as_bytes(),
            resolved,
            reply,
            &mut joined,
            &mut dst,
        )
        .unwrap();
        PathBuf::from(std::ffi::OsStr::from_bytes(
            &dst[..usize::try_from(n).unwrap()],
        ))
    };
    let name = invoke(0, &[]);
    match std::fs::canonicalize(&name) {
        Ok(path) => invoke(1, path.as_os_str().as_bytes()),
        Err(_) => invoke(2, &[]),
    }
}

// The immutable K schedule retains the ordinal of each edit. A
// parallel column holds the bound file's offset in the byte store.
struct Scheduled {
    state: k::XcliFixAsks,
    order: Vec<u8>,
    offsets: Vec<u32>,
    names: Vec<u8>,
}

impl Scheduled {
    fn len(&self) -> usize { self.state.count as usize }

    fn link(&self, index: usize) -> k::XcliFixAsked {
        let row=k::xcli_asked_get(self.state,&self.order,&self.offsets,index.try_into().unwrap()).unwrap();
        assert!(row.level<3);
        row
    }

    fn edit<'a>(&self, records:&[&'a Diagnostic], index:usize) -> (usize,&'a exact_diag::Fix,&'a exact_diag::FileEdit) {
        let link = self.link(index);
        let record = link.record_id as usize;
        let fix = &records[record].fixes[link.fix_id as usize];
        let Action::Edit { files } = &fix.action else {unreachable!()};
        (record,fix,&files[link.edit_id as usize])
    }

    fn file(&self, index: usize) -> (&str,&Path) {
        let file = k::xcli_fix_name_load(&self.names,self.link(index).file).unwrap();
        assert!(file.end > file.identity);
        let identity = &self.names[file.identity as usize+4..file.written as usize];
        let written = &self.names[file.written as usize+4..file.end as usize];
        (std::str::from_utf8(written).unwrap(),Path::new(std::ffi::OsStr::from_bytes(identity)))
    }
}

fn schedule<'a>(
    roots: &'a [Diagnostic],
    cwd: &Path,
) -> (Vec<&'a Diagnostic>, Scheduled, Vec<u8>) {
    // One typed loan. Do not select fixes or flatten the forest here.
    let input = serde_json::to_vec(roots).unwrap();
    schedule_bytes(roots, cwd, &input)
}

fn schedule_bytes<'a>(
    roots: &'a [Diagnostic],
    cwd: &Path,
    input: &[u8],
) -> (Vec<&'a Diagnostic>, Scheduled, Vec<u8>) {
    let mut buf = vec![0; input.len()];
    let mut tape = vec![0; 4 * (input.len() + 1)];
    let mut order = vec![0; input.len() / 16 + 3];
    let mut out = vec![0; input.len() + 16];
    let n = loop {
        let n = k::xcli_fix_schedule(input, &mut buf, &mut tape, &mut order, &mut out).unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        order.resize(order.len() * 2, 0);
        out.resize(out.len() * 2, 0);
    };
    let mut r = Reader(&out[..n]);
    let mut records: Vec<&Diagnostic> = vec![];
    for _ in 0..r.num() {
        let parent = r.num();
        let owner = match parent {
            0 => roots,
            v => &records[v - 1].consequences,
        };
        records.push(&owner[r.num()]);
    }
    let order = r.0.to_vec();
    let mut loan = vec![0;4];
    let state = k::xcli_asked_open(&order,&mut loan).unwrap();
    assert_eq!(state.used,4);
    let mut asked = Scheduled {
        state, order, offsets: vec![0; state.count as usize], names: Vec::new(),
    };
    for i in 0..asked.len() {
        let (_,_,edit) = asked.edit(&records,i);
        let resolved = identity(cwd, &edit.file);
        let path = resolved.as_os_str().as_bytes();
        let at = asked.names.len();
        asked.names.resize(at+8+path.len()+edit.file.len(),0);
        let file = k::xcli_fix_name_store(at.try_into().unwrap(),path,edit.file.as_bytes(),&mut asked.names).unwrap();
        assert!(file.end > file.identity);
        loan.resize(loan.len()+8+path.len(),0);
        assert!(k::xcli_asked_bind(&mut asked.state,&asked.order,&asked.names,file.identity,
                                   &mut asked.offsets,&mut loan).unwrap());
    }
    assert_eq!(asked.state.used as usize,loan.len());
    (records, asked, loan)
}

fn decide<'a>(records:&[&'a Diagnostic], asked: Scheduled, loan: &[u8], dry_run: bool) -> Vec<Item<'a>> {
    let mut work = vec![0; asked.len() * 6];
    let mut dst = vec![0; 8 + asked.len() * 48];
    let n = k::xcli_fix_groups(loan, &mut work, &mut dst).unwrap();
    let packet = &dst[..usize::try_from(n).unwrap()];
    let mut pending = k::xcli_fix_decisions(packet).unwrap();
    assert_ne!(pending.at, 0);
    let mut files = file::Results::new(pending.groups as usize);
    while pending.done < pending.groups {
        let row = k::xcli_fix_request(&mut pending, packet, files.state.count).unwrap();
        assert_ne!(row.count, 0);
        let mut members = Reader(&packet[row.items as usize..row.end as usize]);
        let (_, path) = asked.file(row.first as usize);
        let edits = (0..row.count)
            .map(|_| asked.edit(records, members.num()).2)
            .collect::<Vec<_>>();
        file::decide_into(path, &edits, dry_run, &mut files);
    }
    let r = Reader(&packet[pending.at as usize..]);
    let mut slots = vec![0; asked.len()];
    let list = k::xcli_item_index(asked.state,files.state.count,r.0,&mut slots).unwrap();
    assert!(list.used>0);
    (0..list.count)
        .map(|index| {
            let row=k::xcli_item_get(list,r.0,&slots,index).unwrap();
            let i=row.ask as usize;
            let (record,fix,edit) = asked.edit(records,i);
            let (written,identity) = asked.file(i);
            let outcome=files.read(row,r.0);
            Item {
                record,
                fix,
                edit,
                file: File { written: written.into(), identity: identity.into() },
                outcome,
            }
        })
        .collect()
}
