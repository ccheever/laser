// Exercise the release ABI on grammar-generated inputs. The private Rust
// slot definition and its hash implementation are copied verbatim by run.py.
use exact_secrets::desktop::{FallbackJournalEvent, SecretScope, SecretStoreError};
use exact_secrets::{check_app_name, check_name, verify_android_backup_exclusion, SecretError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
#[allow(unused_imports, dead_code)]
mod k {
    include!(env!("BINDING"));
}
include!(env!("RUST_SLOT"));

const SEED: u64 = 0xb007_51a7_5eed;
const COUNT: usize = 1_000_000;
struct Gen(u64);
impl Gen {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn choose<'a>(&mut self, a: &'a [&'a str]) -> &'a str {
        a[self.next() as usize % a.len()]
    }
}

fn names(g: &mut Gen, i: usize) {
    let mut bytes = [b'a'; 66];
    let n = match i % 8 {
        0 => 0,
        1 => 63,
        2 => 64,
        3 => 65,
        _ => g.next() as usize % 67,
    };
    for b in &mut bytes[..n] {
        *b = b"ab._0-xyz"[g.next() as usize % 9];
    }
    if n != 0 && i % 3 != 0 {
        bytes[g.next() as usize % n] = i as u8;
    }
    let raw = &bytes[..n];
    for app in [false, true] {
        let got = k::sec_name(raw, app).unwrap();
        let Ok(s) = std::str::from_utf8(raw) else {
            assert_eq!(got, 1, "{i} {raw:?}");
            continue;
        };
        let want = if app {
            check_app_name(s)
        } else {
            check_name(s)
        };
        match want {
            Ok(()) => assert_eq!(got, 0, "{i} {app} {s:?}"),
            Err(SecretError::InvalidName(msg)) => {
                let mut out = [0; 160];
                let len = k::sec_invalid(raw, got, &mut out).unwrap() as usize;
                assert_eq!(out.get(..len), Some(msg.as_bytes()), "{i} {app} {s:?}");
            }
            _ => unreachable!(),
        }
    }
    let path = format!(
        "{}/{}{}",
        g.choose(&["", "a", ".", "..", "./a/.."]),
        g.choose(&["..", ".", ".././", "/.", "/.//", ""]),
        std::str::from_utf8(raw).unwrap_or(".")
    );
    let terminal = std::path::Path::new(&path).components().next_back();
    assert_eq!(
        k::sec_named(path.as_bytes()).unwrap(),
        terminal != Some(std::path::Component::ParentDir),
        "{i} {path:?}"
    );
}

fn backup(g: &mut Gen, i: usize) {
    let root = g.choose(&[
        "full-backup-content",
        "cloud-backup",
        "device-transfer",
        "data-extraction-rules",
        "full-backup-content",
        "",
    ]);
    let gap = g.choose(&[" ", "\n", "\t", "\r", "\x0b", "\u{a0}", "", "  <!--x--> "]);
    let q = g.choose(&["'", "\"", "'", "'", ""]);
    let domain = g.choose(&[
        "file",
        "sharedpref",
        "file",
        "files",
        "f<!-- -->ile",
        "x>",
        "",
    ]);
    let path = g.choose(&[
        "exact_secrets",
        "./exact_secrets",
        "exact_secrets/",
        "exact_secrets",
        "other",
        "",
    ]);
    let before = g.choose(&[
        "",
        "<!--comment-->",
        "<?xml?>",
        "<cloud-backup>",
        "<device-transfer>",
        "<!--",
        "<!",
        "<",
    ]);
    let extra = g.choose(&[
        "",
        "/",
        " domain='x'/",
        " path='exact_secrets'",
        " / ",
        "<!--",
    ]);
    let end = g.choose(&[
        "",
        "<device-transfer><exclude domain='file' path='exact_secrets'/></device-transfer>",
        "<cloud-backup><exclude domain='file' path='./exact_secrets'/></cloud-backup>",
        "<!--",
        "-->",
        "<cloud-backup/>",
    ]);
    let mut xml=format!("{before}<{root}><exclude{gap}domain={q}{domain}{q} path={q}{path}{q}{extra}></{root}>{end}").into_bytes();
    if i % 7 == 0 {
        let at = g.next() as usize % xml.len();
        xml[at] = (i / 7) as u8;
    }
    if i % 17 == 1 {
        let duplicate = g.choose(&["domain='file' domain='x' path='exact_secrets'",
            "domain='x' domain='file' path='exact_secrets'",
            "path='exact_secrets' path='x' domain='file'",
            "path='x' path='exact_secrets' domain='sharedpref'"]);
        xml = format!("<full-backup-content><exclude {duplicate}/></full-backup-content>").into_bytes();
    }
    let got = k::sec_backup(&xml).unwrap();
    let want = match std::str::from_utf8(&xml) {
        Err(_) => 3,
        Ok(s) => match verify_android_backup_exclusion(s) {
            Ok(()) => 0,
            Err(SecretError::Unavailable(msg)) => {
                let mut out = [0; 128];
                let tag = if got == 2 { 2 } else { 3 };
                let n = k::sec_reason(tag, &mut out).unwrap() as usize;
                assert_eq!(&out[..n], msg.as_bytes(), "{i} {s:?}");
                if msg.contains("unterminated") {
                    2
                } else {
                    1
                }
            }
            _ => unreachable!(),
        },
    };
    assert_eq!(got, want, "{i} {:?}", String::from_utf8_lossy(&xml));
}

fn target(g: &mut Gen, i: usize) {
    let words = [
        "", " ", "app", "drive", "a/%.?", "é", "\u{85}", "\t", "\u{2003}", "🔑", "none", "a\0b",
        "a\n", "\\\"",
    ];
    let app = g.choose(&words);
    let group = g.choose(&words);
    let drive = g.choose(&words);
    let key = format!(
        "{}{}",
        g.choose(&words),
        char::from_u32((i % 256) as u32).unwrap()
    );
    let group = (i & 1 != 0).then_some(group);
    let drive = (i & 2 != 0).then_some(drive);
    let scope = SecretScope {
        app_id: app.into(),
        app_group: group.map(String::from),
        drive_scope: drive.map(String::from),
    };
    let mut out = [0; 512];
    let got = k::sec_target(
        app.as_bytes(),
        group.unwrap_or("").as_bytes(),
        drive.unwrap_or("").as_bytes(),
        key.as_bytes(),
        group.is_some(),
        drive.is_some(),
        &mut out,
    )
    .unwrap() as usize;
    match scope.canonical_target_name(&key) {
        Ok(s) => assert_eq!(out.get(..got), Some(s.as_bytes()), "{i} {scope:?} {key:?}"),
        Err(SecretStoreError::InvalidKey { reason }) => {
            let n=k::sec_slot_text(got as u32,b"",0,0,0,&mut out).unwrap();
            assert_eq!(out.get(..n as usize),Some(reason.as_bytes()));
            assert!((1..=4).contains(&got), "{i} {scope:?} {key:?}");
            assert_eq!(
                reason,
                format!(
                    "{} must be non-empty without control characters",
                    ["app_id", "app_group", "drive_scope", "secret key"][got - 1]
                ),
                "{i} {scope:?} {key:?}"
            );
        }
        _ => unreachable!(),
    }
    let rev = g.next();
    let name=if i&1==0 {"secrets.slot0.json"} else {"secrets.slot1.json"};
    let pid=rev as u32;
    let attempt=(i%64) as u32;
    let n=k::sec_slot_text(0,name.as_bytes(),pid,rev,attempt,&mut out).unwrap() as usize;
    assert_eq!(&out[..n],format!(".{name}.{pid}.{rev}.{attempt}.tmp").as_bytes());
    let old = g.choose(&[
        "",
        "0",
        "001",
        "+10",
        "-1",
        "18446744073709551615",
        "18446744073709551616",
        "x",
        "3",
        "7",
    ]);
    let name = format!("a.r9.x.r{rev}");
    let entry = format!(".flight-a.r9.{}.r{old}~", g.choose(&["x", "y"]));
    let expected = entry
        .strip_prefix(".flight-a.r9.x.r")
        .and_then(|s| s.strip_suffix('~'))
        .and_then(|s| s.parse::<u64>().ok())
        .is_some_and(|v| v < rev);
    assert_eq!(
        k::sec_prune(name.as_bytes(), entry.as_bytes()).unwrap(),
        expected,
        "{i} {name} {entry}"
    );
}

fn nested(g: &mut Gen, i: usize) -> String {
    let depth = match i % 4096 {
        0 => 129,
        1 => 512,
        _ => g.next() as usize % 6,
    };
    let v = g.choose(&[
        "true",
        "null",
        "false",
        "-1.2e+3",
        "0",
        "[]",
        "{}",
        "\"\\udc00\"",
        "[1,]",
        "01",
        "123",
        "\"a\\nb\"",
    ]);
    format!("{}{}{}", "[{\"a\":".repeat(depth), v, "}]".repeat(depth))
}

fn event(g: &mut Gen, i: usize) {
    let n = g.next();
    let a = g.choose(&[
        "x",
        "",
        "a\\u0000",
        "🍇",
        "a\\n",
        "\\uD800",
        "\\ud83d\\ude00",
        "\\t",
        "a\rb",
        "\\b\\f",
        "q\\\"",
    ]);
    let seq = match i % 12 {
        0 => "18446744073709551615".to_owned(),
        1 => "18446744073709551616".to_owned(),
        2 => "-0".to_owned(),
        3 => "1.0".to_owned(),
        _ => n.to_string(),
    };
    let hash = format!("hash-{i}");
    let extra = nested(g, i);
    let line = match i % 6 {
        0 => format!("[{seq},\"{a}\",\"{hash}\"]"),
        1 => format!("{{\"seq\":{seq},\"seq\":1,\"event\":\"{a}\",\"target_hash\":\"{hash}\"}}"),
        2 => format!("{{\"event\":\"{a}\",\"target_hash\":\"{hash}\",\"s\\u0065q\":{seq}}}"),
        _ => format!(
            "{{\"extra\":{extra},\"seq\":{seq},\"event\":\"{a}\",\"target_hash\":\"{hash}\"}}"
        ),
    };
    let mut raw = format!(" \t\n  {line}\r\n").into_bytes();
    if i % 5 == 0 {
        let pos = g.next() as usize % raw.len();
        raw[pos] = (i / 5) as u8;
    }
    for width in [i % (raw.len()+1),raw.len()] {
        let chunk=&raw[..width];
        let last=width==raw.len();
        let expected=chunk.iter().position(|b|*b==10).map(|at|at+1).unwrap_or(if last {width} else {0});
        assert_eq!(k::sec_line(chunk,last).unwrap() as usize,expected,"{i} {chunk:?}");
    }
    let mut event = vec![0; raw.len()];
    let mut hash = vec![0; raw.len()];
    let mut sizes = [0; 3];
    let mut at = 0;
    let mut decoded = Vec::new();
    let ok = loop {
        let end = k::sec_next(&raw, at, &mut event, &mut hash, &mut sizes).unwrap();
        if end == 0 {
            break true;
        }
        if end == u32::MAX {
            break false;
        }
        assert!(end > at && end as usize <= raw.len());
        at = end;
        decoded.push((
            sizes[0],
            event[..sizes[1] as usize].to_vec(),
            hash[..sizes[2] as usize].to_vec(),
        ));
    };
    let want = std::str::from_utf8(&raw).ok().and_then(|s| {
        s.lines()
            .filter(|s| !s.trim().is_empty())
            .map(serde_json::from_str::<FallbackJournalEvent>)
            .collect::<Result<Vec<_>, _>>()
            .ok()
    });
    assert_eq!(ok, want.is_some(), "{i} {raw:?}");
    if let Some(events) = want {
        assert_eq!(events.len(), decoded.len(), "{i} {raw:?}");
        for (v, d) in events.iter().zip(decoded) {
            assert_eq!(
                (v.seq, v.event.as_bytes(), v.target_hash.as_bytes()),
                (d.0, d.1.as_slice(), d.2.as_slice()),
                "{i} {raw:?}"
            );
        }
    }
}

fn slot(g: &mut Gen, i: usize) {
    let mut entries = BTreeMap::new();
    let seq = if i % 33 == 0 { u64::MAX } else { g.next() };
    let key = if i % 103 == 0 { String::new() } else { format!("k{}", i % 73) };
    let v = g.choose(&["", "\"", "\\", "é🍇", "\x01", "\x1e", "\x1f", " ", "!", "\x1f \x7f", "\n", "a\rb", "x\t"]);
    entries.insert(key.clone(), format!("{i}{v}"));
    entries.insert("z".into(), v.to_owned());
    let rec = ChecksummedSlot::new(seq, entries);
    let mut raw = serde_json::to_vec(&rec).unwrap();
    match i % 7 {
        0 => raw = serde_json::to_vec(&(seq, &rec.entries, &rec.sha256)).unwrap(),
        1 | 2 => raw
            .splice(1..1, format!("\"extra\":{},", nested(g, i)).bytes())
            .for_each(drop),
        3 => {
            let pos = g.next() as usize % raw.len();
            raw[pos] = (i / 7) as u8;
        }
        4 => {
            raw.truncate(g.next() as usize % raw.len());
        }
        5 => raw
            .splice(1..1, b"\"seq\":1,".iter().copied())
            .for_each(drop),
        _ => (),
    }
    if i % 97 == 0 {
        raw = serde_json::to_vec(&rec).unwrap();
        raw.splice(1..1, b"\"extra\":\"\xff\",".iter().copied())
            .for_each(drop);
    }
    if i % 101 == 0 {
        let orig = serde_json::to_string(&rec).unwrap();
        let text = orig.replace("\"entries\":{", "\"entries\":{\"z\":\"obsolete\",");
        raw = text.into_bytes();
    }
    if i % 103 == 0 {
        let orig = serde_json::to_string(&rec).unwrap();
        raw = orig.replace(r#""entries":{"#, r#""entries":{"":"","#).into_bytes();
    }
    let want = serde_json::from_slice::<ChecksummedSlot>(&raw)
        .ok()
        .filter(|s| s.verify());
    let mut result = [0; 2];
    let size = k::sec_slot_size(raw.len() as u32, key.as_bytes(), v.as_bytes(), 2).unwrap();
    assert!(size > 0, "{i} {raw:?}");
    let mut out = vec![0; size as usize];
    let mut call = |op| {
        let status = k::sec_slot(
            &raw,
            key.as_bytes(),
            v.as_bytes(),
            op,
            &mut out,
            &mut result,
        )
        .unwrap();
        (status, result[0], out[..result[1] as usize].to_vec())
    };
    let got = call(0);
    assert_eq!(
        got.0 == 0,
        want.is_some(),
        "{i} {:?}",
        String::from_utf8_lossy(&raw)
    );
    if let Some(mut s) = want {
        assert_eq!(got.1, s.seq);
        let read = call(1);
        let expected = s.entries.get(&key);
        assert_eq!(read.0, if expected.is_some() { 0 } else { 2 });
        assert_eq!(read.2, expected.map(|s| s.as_bytes()).unwrap_or_default());
        let set = i % 2 == 0;
        let changed = call(if set { 2 } else { 3 });
        if s.seq == u64::MAX {
            assert_eq!(changed.0, 3);
            return;
        }
        if set {
            s.entries.insert(key, v.into());
        } else {
            s.entries.remove(&key);
        }
        let next = ChecksummedSlot::new(s.seq + 1, s.entries);
        assert_eq!(
            changed,
            (0, next.seq, serde_json::to_vec(&next).unwrap()),
            "{i} {raw:?}"
        );
    }
}

fn main() {
    let mut g = Gen(SEED);
    let mut metadata = Gen(SEED ^ 711);
    let mut paths = Gen(SEED ^ 1882);
    let mut leases = Gen(SEED ^ 1883);
    for i in 0..COUNT {
        names(&mut g, i);
        target(&mut g, i);
        backup(&mut g, i);
        event(&mut g, i);
        slot(&mut g, i);
        inspection(&mut metadata, i);
        traversal(&mut paths, i);
        marker(&mut leases, i);
    }
    println!("{{\"seed\":{SEED},\"iterations\":{COUNT}}}");
}

fn inspection(g: &mut Gen, i: usize) {
    let sec = g.next();
    let nanos = (g.next() % 1_000_000_000) as u32;
    let mut dst = [0;32];
    let n = k::sec_stamp(sec,nanos,&mut dst).unwrap();
    let birth = std::time::Duration::new(sec,nanos);
    assert_eq!(&dst[..n as usize],format!("{:032x}",birth.as_nanos()).as_bytes(),"{i} {birth:?}");
    let n = k::sec_aside(b".exposed~",sec,&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],format!(".exposed~.{sec}").as_bytes(),"{i} {sec}");
    let binding = sec.to_le_bytes();
    let p = i % 9;
    let binding = &binding[..p];
    let mut seen = binding.to_vec();
    match i%5 {
        0 => seen.push(b'/'),
        1 => seen.extend_from_slice(b"/x"),
        2 => seen.push(g.next() as u8),
        3 if p>0 => seen[0]^=1,
        _ => (),
    }
    assert_eq!(k::sec_marker(&seen,binding,true).unwrap(),seen.strip_prefix(binding)==Some(b"/"),"{i} {seen:?} {binding:?}");
    assert_eq!(k::sec_marker(&seen,binding,false).unwrap(),seen==binding,"{i} {seen:?} {binding:?}");
    let child: &[u8] = match i%7 { 0=>b".",1=>b"..",2=>b".lease~",3=>b".stage~",_=>&seen };
    assert_eq!(k::sec_populated(child,b".lease~",b".stage~").unwrap(),!matches!(child,b"."|b".."|b".lease~"|b".stage~"),"{i} {child:?}");
}

#[allow(dead_code,unused_imports)]
mod trail {
    include!(env!("TRAIL_RS"));
}

use std::path::PathBuf;
include!("walk_types.rs");

fn traversal(g:&mut Gen,i:usize) {
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    let raw=g.next().to_le_bytes();
    let mut path=Vec::from(&b"/a/"[..]);
    path.extend_from_slice(&raw);
    let mut second=path.clone();
    let first=g.choose(&["./b","c/../d","//a/b/",".","/","a/./c","..","/a/./b"]);
    let mut last=first.to_owned();
    let mut device=g.next();
    let index=g.next();
    let original=device;
    match i%7 {
        0=>last.push_str("/./"),
        1=>last.push('x'),
        2=>device^=1,
        3=>second.push(0xff),
        4=>second.extend_from_slice(b"//."),
        5=>last=last.replace('/',"//"),
        _=>(),
    }
    let entry=|p:&[u8],target:&str,device|SymlinkTraversal{
        links:vec![(Path::new(std::ffi::OsStr::from_bytes(p)).to_path_buf(),target.into(),FileIdentity{device,index})],detours:vec![]
    };
    let expected=entry(&path,first,original)==entry(&second,&last,device);
    let mut t=trail::host::Session::new(1).unwrap();
    t.create(0).unwrap();
    assert_eq!(t.note_hop(0,&path,first.as_bytes(),original,index,true,false).unwrap(),0);
    assert_eq!(t.note_hop(0,&second,last.as_bytes(),device,index,true,true).unwrap(),0);
    assert_eq!(t.trace_same(0).unwrap()==1,expected,"{i} {path:?} {second:?} {first:?} {last:?}");
}

#[allow(dead_code,unused_imports)]
mod held {
    include!(env!("HELD_RS"));
}

fn marker(g:&mut Gen,i:usize) {
    let (a,b,c,d)=(g.next(),g.next(),g.next(),g.next());
    let header=format!("2 {a} {b} {c} {d}\n");
    let mut path=vec![b'/'];
    path.extend_from_slice(&g.next().to_le_bytes());
    let mut binding=header.as_bytes().to_owned();
    binding.extend_from_slice(&path);
    let mut t=held::host::Session::new(1).unwrap();
    t.create(0).unwrap();
    assert_eq!(t.retain(0,header.as_bytes(),&path).unwrap(),0);
    let mut dst=vec![0;binding.len()];
    assert_eq!(t.held_marker(0,&mut []).unwrap() as usize,binding.len());
    assert_eq!(t.held_marker(0,&mut dst).unwrap() as usize,binding.len());
    assert_eq!(dst,binding,"{i}");
}
