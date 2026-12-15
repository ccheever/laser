use super::bytes;
use exact_fs::{fs_more::digest, *};
use exact_grants::GrantSet;
use std::{fs::File, time::Duration};

pub fn cases() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hello.txt");
    let mut i = 0;
    for alg in [
        "SHA-256", "sHa384", "SHA-512", "sha256", "SHA-384", "ShA512", "md5",
    ] {
        for n in [0, 3, 56, 112, 129, 257] {
            let input: Vec<u8> = if n == 3 {
                b"abc".to_vec()
            } else {
                (0..n).map(|j| (j * 13) as u8).collect()
            };
            std::fs::write(&path, &input).unwrap();
            let text = digest(File::open(&path).unwrap(), alg);
            println!("pub fn test_efs_hash_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet size=efs_algorithm({})",bytes(alg.as_bytes()));
            i += 1;
            let Ok(hex) = text else {
                println!("\treturn size==0");
                break;
            };
            println!("\tvar a: FixedArray[u32,26]=fixed_new()\n\tvar b: FixedArray[u64,25]=fixed_new()\n\tvar h: FixedArray[u8,128]=fixed_new()");
            for (flags, piece) in [(1, &input[..n / 2]), (2, &input[n / 2..])] {
                println!("\tif not efs_digest(size:,flags: {flags},s: {},edit small: a.as_mut_slice(),edit wide: b.as_mut_slice(),edit dst: h.as_mut_slice()): return false",bytes(piece));
            }
            println!(
                "\treturn size*2=={} and gr_eq(a: h.as_slice().take(size*2),b: b\"{hex}\")",
                hex.len()
            );
        }
    }
    let table = LockTable::new();
    let b = LockTable::new();
    let first = table
        .lock(File::open(&path).unwrap(), Duration::ZERO)
        .unwrap();
    let conflict = b
        .lock(File::open(&path).unwrap(), Duration::ZERO)
        .unwrap_err();
    assert!(conflict.starts_with("EBUSY:"));
    println!("pub fn test_efs_busy() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,64]=fixed_new()\n\tlet n=efs_busy(edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",bytes(conflict.as_bytes()));
    let invalid = b.take(&first.to_string()).is_none();
    table.unlock(&first.to_string()).unwrap();
    let next = table
        .lock(File::open(&path).unwrap(), Duration::ZERO)
        .unwrap();
    println!("pub fn test_efs_lock() -> bool:
\tfacets no_gc, fuel
\tvar slots: FixedArray[u64,12]=fixed_new()
\tvar other: FixedArray[u64,12]=fixed_new()
\tlet i=efs_locks(edit slots: slots.as_mut_slice(),command: 0,handle: b\"\")
\tif i<2 or slots[i]!={first}: return false
\tif efs_wait(completion: 1,elapsed: 0,timeout: 0)!=5: return false
\tif efs_acquire(event: 1,code: 4,elapsed: 0,timeout: 0)!=2: return false
\tif efs_acquire(event: 1,code: 13,elapsed: 0,timeout: 0)!=2: return false
\tif efs_acquire(event: 2,code: 0,elapsed: 1,timeout: 2)!=20: return false
\tif efs_acquire(event: 1,code: 9,elapsed: 0,timeout: 0)!=9: return false
\tif (efs_locks(edit slots: other.as_mut_slice(),command: 1,handle: b\"{first}\")==0)!={invalid}: return false
\tif efs_locks(edit slots: slots.as_mut_slice(),command: 1,handle: b\"{first}\")!=i: return false
\tlet j=efs_locks(edit slots: slots.as_mut_slice(),command: 0,handle: b\"\")
\treturn j>=2 and slots[j]=={next} and slots[1]=={}",table.len());
    let dirs = AppDirectories::new(dir.path(), dir.path(), dir.path()).unwrap();
    let g = GrantSet::parse("fs.read app:/\nfs.write app:/").unwrap();
    for (i, s) in ["493", " +420 ", "4607", "-1", "4294967296", "abc", ""]
        .iter()
        .enumerate()
    {
        let mode = match run(
            &g,
            Some(&dirs),
            FsOp::Chmod,
            "app:/data/hello.txt",
            None,
            Some(s.as_bytes()),
        ) {
            Ok(_) => match run(
                &g,
                Some(&dirs),
                FsOp::Stat,
                "app:/data/hello.txt",
                None,
                None,
            )
            .unwrap()
            {
                FsResult::Stat(st) => st.mode,
                _ => unreachable!(),
            },
            Err(FsError::InvalidArgument(_)) => u32::MAX,
            Err(e) => panic!("{e}"),
        };
        println!("pub fn test_efs_mode_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_mode({})=={mode}",bytes(s.as_bytes()));
    }
}

pub fn completions() {
    let mut f = tempfile::tempfile().unwrap();
    use std::io::{Seek, Write};
    f.write_all(b"abc").unwrap();
    for size in [256, 384, 512] {
        f.rewind().unwrap();
        let text = digest(f.try_clone().unwrap(), &format!("SHA-{size}")).unwrap();
        println!("pub fn test_efs_stream_{size}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_stream_case(size: {},expected: b\"{text}\")",size/8);
    }
    let table = LockTable::new();
    for i in 0..10 {
        let n = table
            .lock(tempfile::tempfile().unwrap(), Duration::ZERO)
            .unwrap();
        println!("pub fn test_efs_growth_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_growth_case(length: {},handle: {n})",table.len());
    }
    for (i, key) in [
        "0",
        "+1",
        "1",
        " 2",
        "18446744073709551616",
        "-2",
        "10",
        "03",
        "+",
    ]
    .iter()
    .enumerate()
    {
        let t = LockTable::new();
        for _ in 0..10 {
            t.lock(tempfile::tempfile().unwrap(), Duration::ZERO)
                .unwrap();
        }
        let ok = t.take(key).is_some();
        println!("pub fn test_efs_take_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar slots: FixedArray[u64,36]=fixed_new()\n\tfor j in 0..<10:\n\t\tlet _=efs_locks(edit slots: slots.as_mut_slice(),command: 0,handle: b\"\")\n\treturn (efs_locks(edit slots: slots.as_mut_slice(),command: 1,handle: {})>=2)=={ok} and efs_lock_count(slots.as_slice())=={}",bytes(key.as_bytes()),t.len());
    }
}
