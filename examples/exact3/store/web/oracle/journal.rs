use super::*;
use exact_store_api::Refusal;
use exact_store_files::{FileLayer, Refusal as Io};

#[derive(Default)]
pub(crate) struct Files {
    pub(crate) slots: [Option<Vec<u8>>; 2],
    pub(crate) calls: Vec<(u32, u32, u64, u32, Vec<u8>)>,
    pub(crate) offsets: Vec<u64>,
    pub(crate) fault: Option<(usize, u32)>,
}

impl Files {
    fn io(&mut self, op: u32, file: u32, n: u64) -> Result<(), Io> {
        let code = match self.fault {
            Some((index, c)) if index == self.calls.len() => c,
            _ if self.slots[file as usize].is_none() && op == 1 => 1,
            _ => 0,
        };
        self.calls.push((op, file, n, code, vec![]));
        match code {
            0 => Ok(()),
            1 => Err(Io::NotFound),
            2 => Err(Io::ShortRead),
            3 => Err(Io::NoSpace),
            4 => Err(Io::Host("disk".into())),
            5 => Err(Io::AccessDenied("denied".into())),
            _ => unreachable!(),
        }
    }
}

impl FileLayer for Files {
    fn len(&mut self, file: u32) -> Result<u64, Io> {
        let n = self.slots[file as usize]
            .as_ref()
            .map_or(0, |v| v.len() as u64);
        self.io(1, file, n)?;
        Ok(n)
    }
    fn read(&mut self, file: u32, at: u64, dst: &mut [u8]) -> Result<(), Io> {
        self.offsets.push(at);
        self.io(2, file, dst.len() as u64)?;
        dst.copy_from_slice(
            &self.slots[file as usize].as_ref().unwrap()[at as usize..][..dst.len()],
        );
        self.calls.last_mut().unwrap().4 = dst.to_vec();
        Ok(())
    }
    fn write(&mut self, file: u32, at: u64, b: &[u8]) -> Result<(), Io> {
        assert_eq!(at, 0);
        self.io(3, file, b.len() as u64)?;
        self.slots[file as usize] = Some(b.to_vec());
        Ok(())
    }
    fn flush(&mut self, file: u32) -> Result<(), Io> {
        self.io(4, file, 0)
    }
    fn truncate(&mut self, file: u32, n: u64) -> Result<(), Io> {
        self.io(5, file, n)
    }
}

fn fields(m: manifest::Manifest) -> Vec<u64> {
    let mut dst = vec![
        m.generation,
        m.epoch,
        m.next as u64,
        m.frozen.unwrap_or(0) as u64,
        m.log.unwrap_or(0) as u64,
        m.first,
        m.runs().count() as u64,
    ];
    for run in m.runs() {
        dst.extend([run.number as u64, run.length, run.checksum as u64]);
    }
    dst
}

fn replay(i: usize, a: Option<Vec<u8>>, b: Option<Vec<u8>>, fault: Option<(usize, u32)>) {
    let mut files = Files {
        slots: [a, b],
        fault,
        ..Default::default()
    };
    let result = manifest::latest(&mut files);
    let status = match result.as_ref() {
        Ok(_) => 0,
        Err(Refusal::CannotRecover(e)) if e == "manifest generations are tied" => 131094,
        Err(Refusal::CannotRecover(e)) if e == "required file bytes are missing" => 269,
        Err(Refusal::HostFailure(_)) => 263,
        Err(Refusal::AccessDenied(_)) => 264,
        Err(Refusal::Full) => 262,
        Err(e) => codecs::status(e.clone()),
    };
    codecs::case("recover", i);
    println!("\tvar state: FixedArray[u64, 64]=fixed_new()");
    println!("\tvar op=sw_manifest_latest(edit state: state.as_mut_slice(), token: 0, status: 0, length: 0, data: b\"\", rule: 0)");
    for (j, (op, slot, len, error, bytes)) in files.calls.iter().enumerate() {
        let token = j + 1;
        println!("\tif op!={op} or state[1]!={slot} or state[7]!={token}: return false");
        if *op == 2 {
            println!("\tif state[6]!={len}: return false");
        }
        println!("\top=sw_manifest_latest(edit state: state.as_mut_slice(), token: {token}, status: {error}, length: {len}, data: {}, rule: 0)",literal(bytes));
    }
    println!("\tif op!={status}: return false");
    if let Ok(result) = result {
        if let Some((slot, m)) = result {
            println!("\tif state[5]!={slot}: return false");
            let pos = 8 + slot * 28;
            for (j, v) in fields(m).iter().enumerate() {
                println!("\tif state[{}]!={v}: return false", pos + j as u32);
            }
            println!(
                "\tif sw_manifest_destroyed(state[{}])!={}: return false",
                pos + 5,
                m.destroyed()
            );
            for file in [0, 2, 8, 19, 21, m.next] {
                println!("\tif sw_manifest_names(m: state.as_slice().tail({pos}), file: {file})!={}: return false",m.names(file));
            }
            let mut out = Files::default();
            manifest::write(&mut out, slot, m).unwrap();
            let expected = out.slots[slot as usize].as_ref().unwrap();
            println!("\tvar dst: FixedArray[u8, 184]=fixed_new()");
            println!("\tif not sw_manifest_write(m: state.as_slice().tail({pos}), edit dst: dst.as_mut_slice()): return false");
            println!(
                "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
                literal(expected)
            );
        } else {
            println!("\tif state[5]!=as_u64(SW_NONE): return false");
        }
    }
    println!("\treturn true");
}

pub fn tests() {
    let root =
        std::path::Path::new(env!("LANE_ROOT")).join("rust/store/web/tests/fixtures/format-1");
    let mut i = 0;
    let mut add = |a, b, fault| {
        replay(i, a, b, fault);
        i += 1;
    };
    for image in fixture::IMAGES {
        let read = |slot: &str| {
            fixture::decode(&std::fs::read_to_string(root.join(image).join(slot)).unwrap())
        };
        let a = read("0");
        let b = read("1");
        add(Some(a.clone()), Some(b.clone()), None);
        add(Some(b.clone()), Some(a.clone()), None);
        add(Some(a.clone()), Some(a.clone()), None);
        add(Some(b"alien".to_vec()), Some(b), None);
        for at in [0, 12, 16, 36, 39, 40, 44, 55, 120, 183] {
            let mut bad = a.clone();
            bad[at] ^= 1;
            add(Some(bad), None, None);
        }
    }
    let slot = web::manifest_shown(3, 9, 8, [0, 2]).unwrap();
    add(None, None, None);
    add(Some(vec![]), Some(vec![0; 184]), None);
    add(Some(vec![0; 185]), None, None);
    for n in [1, 8, 11, 12, 15, 16, 40, 183] {
        add(Some(slot[..n].to_vec()), None, None);
    }
    for (kind, unit) in LATER {
        let mut b = slot.clone();
        b[10] = kind;
        b[11] = unit;
        let sum = format::checksum(&[&b[..12]]);
        b[12..16].copy_from_slice(&sum.to_le_bytes());
        add(Some(b.clone()), Some(slot.clone()), None);
        add(Some(slot.clone()), Some(b), None);
    }
    for j in 0..4 {
        for code in 1..=5 {
            add(Some(slot.clone()), Some(slot.clone()), Some((j, code)));
        }
    }
    for (runs, logs) in [
        (7u32, 1u32),
        (7, 2),
        (4, 16),
        (8, 0),
        (6, 2),
        (2, 0),
        (4, 3),
    ] {
        let mut b = slot[..36].to_vec();
        b[32..36].copy_from_slice(&44u32.to_le_bytes());
        b.extend(runs.to_le_bytes());
        for r in 0..runs {
            b.extend((3 + r).to_le_bytes());
            b.extend(60u64.to_le_bytes());
            b.extend(33u32.to_le_bytes());
        }
        b.extend(logs.to_le_bytes());
        for r in 0..logs {
            b.extend((12 + r).to_le_bytes());
        }
        b.extend(1u64.to_le_bytes());
        b.extend(format::checksum(&[&b]).to_le_bytes());
        b.resize(184, 0);
        add(Some(b.clone()), None, None);
        b[20] ^= 1;
        add(Some(b), None, None);
    }
    let mut destroyed = Files::default();
    let m = manifest::Manifest {
        generation: 4,
        epoch: 0,
        next: 3,
        log: None,
        frozen: None,
        runs: [None; 7],
        first: 0,
    };
    manifest::write(&mut destroyed, 0, m).unwrap();
    add(destroyed.slots[0].clone(), None, None);
}

pub fn private_state() {
    // A replay cannot give a Rust synchronous read a stale completion.
    codecs::case("token", 0);
    println!("\tvar s: FixedArray[u64, 64]=fixed_new()");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 0, status: 0, length: 0, data: b\"\", rule: 0)!=1: return false");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 0, status: 0, length: 4, data: b\"\", rule: 0)!=SW_NONE: return false");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 1, status: 0, length: 4, data: b\"\", rule: 0)!=2: return false");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 2, status: 0, length: 0, data: b\"x\", rule: 0)!=SW_NONE: return false");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 2, status: 0, length: 0, data: b\"abcd\", rule: 0)!=1: return false");
    println!("\tif sw_manifest_latest(edit state: s.as_mut_slice(), token: 3, status: 1, length: 0, data: b\"\", rule: 0)!=SW_FOREIGN: return false");
    println!("\treturn sw_manifest_latest(edit state: s.as_mut_slice(), token: 3, status: 1, length: 0, data: b\"\", rule: 0)==SW_NONE");
    for (i, mask) in [0u32, 1, 7, 73, 127].into_iter().enumerate() {
        let runs = std::array::from_fn(|j| {
            (mask & (1 << j) != 0).then_some(run::File {
                number: j as u32,
                length: 66,
                checksum: 0,
            })
        });
        let manifest = manifest::Manifest {
            generation: 1,
            epoch: 1,
            next: 8,
            log: Some(2),
            frozen: None,
            runs,
            first: 1,
        };
        codecs::case("indices", i);
        println!("\tvar dst: FixedArray[u32, 7]=fixed_new()");
        println!("\tif sw_manifest_indices(present: {mask}, edit indices: dst.as_mut_slice())!={}: return false",manifest.runs().count());
        for (j, r) in manifest.runs().enumerate() {
            println!("\tif dst[{j}]!={}: return false", r.number);
        }
        println!("\treturn true");
    }
}
