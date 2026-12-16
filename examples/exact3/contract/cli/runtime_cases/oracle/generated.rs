// Additional native stress check for the only local byte-key operation.
mod lookup { include!("abi/lookup.rs"); }

fn main() {
    const ABSENT: u32 = u32::MAX;
    let mut state = 0xc105_7e57u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    let mut counts = [0u32; 3];
    let mut key = Vec::new();
    let mut pool = Vec::new();
    let mut rows = Vec::new();
    let mut want = Vec::new();
    for i in 0..1_000_000 {
        key.clear();
        pool.clear();
        rows.clear();
        want.clear();
        want.extend([ABSENT, 0]);
        match i % 16 {
            0 => key.push((i / 16) as u8),
            1 => key.push(0),
            2 => key.extend("e\u{301}\r\n🌿".as_bytes()),
            3 => key.extend("é".as_bytes()),
            4 => key.resize(255, b'x'),
            5 => (),
            6 | 7 => key.extend((0..next()%17).map(|_| next() as u8)),
            _ => key.extend((0..next()%17).map(|_| (next()%128) as u8)),
        }
        for j in 0..next()%12 {
            let id = next();
            let pos = pool.len();
            let missing = next()%5 == 0;
            if !missing {
                if next()%2 == 0 { pool.extend(&key); }
                else { pool.extend((0..next()%6).map(|_| next() as u8)); }
            }
            let len = pool.len()-pos;
            let matches = !missing && pool[pos..] == key;
            let text = u32::try_from(pool.len()).unwrap();
            pool.extend([j as u8,b'\n']);
            rows.extend([id, if missing {ABSENT} else {u32::try_from(pos).unwrap()}, u32::try_from(len).unwrap(), text, 2]);
            if matches {
                if want.len()==2 { want[..2].copy_from_slice(&[text,2]); }
                want.push(id);
            }
        }
        let mut dst = [0;16];
        let space = (next()%17) as usize;
        let expected = if std::str::from_utf8(&key).is_err() { -2 }
            else if space < want.len() { -1 } else { i64::try_from(want.len()).unwrap() };
        let got = lookup::cli_runtime_lookup(&rows,&pool,&key,&mut dst[..space]).unwrap();
        assert!(got==expected && (got<0 || dst[..want.len()]==want),
            "case {i} key {key:?} pool {pool:?} rows {rows:?} space {space} expected {expected} {want:?}, got {got} {dst:?}");
        counts[(-got.min(0)) as usize]+=1;
    }
    println!("{} {} {}",counts[0],counts[1],counts[2]);
}
