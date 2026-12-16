// Differential exercise of public string operations against the stock rlib.
// These functions accept str. Invalid UTF-8 cannot be passed to the reference.
use delivery_k::{assets, boot, collection, faults, transfer, trust};
use exact_delivery as stock;
use stock::{Error, Result};
include!(env!("PRIVATE_ORACLE"));

mod audit;
mod store_audit;
mod boot_audit;
mod config_audit;
mod input_audit;
mod record_audit;
mod evolution_audit;
mod queue_audit;
struct BootId(u64);

struct Seed(u64);

impl Seed {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick<'a>(&mut self, words: &[&'a str]) -> &'a str {
        words[self.next() % words.len()]
    }
}

fn main() {
    assert_eq!(admission::count32(u32::MAX as usize).unwrap(), u32::MAX);
    assert_eq!(admission::count32(u32::MAX as usize + 1).unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    let mut random = Seed(0xbf15_0ebe_dcda_7131);
    let mut counts = [0usize; 15];
    let mut accepted = [0usize; 13];
    for i in 0..1_000_000 {
        let mut digest = [0; 32];
        for byte in &mut digest {
            *byte = random.next() as u8;
        }
        let mut text = stock::encode_hex(digest);
        let mut buffer = [0; 64];
        assert_eq!(
            transfer::del_hex(&digest, &mut buffer).unwrap(),
            64,
            "{i} {digest:?}"
        );
        assert_eq!(&buffer, text.as_bytes(), "{i} {digest:?}");
        counts[0] += 1;
        let cursor = random.next() % 64;
        match i % 8 {
            0 => text.truncate(cursor),
            1 => text.insert(cursor, (random.next() % 128) as u8 as char),
            2 => text.replace_range(cursor..=cursor, "G"),
            3 => text.replace_range(30..34, "🙂"),
            4 => text.make_ascii_uppercase(),
            5 => text.replace_range(cursor..=cursor, &((i % 128) as u8 as char).to_string()),
            _ => {}
        }
        let mut decoded = [0; 32];
        let value = transfer::del_unhex(text.as_bytes(), &mut decoded)
            .unwrap()
            .then_some(decoded);
        assert_eq!(value, stock::decode_hex(&text), "{i} {text:?}");
        counts[1] += 1;
        accepted[0] += value.is_some() as usize;

        let mut origin = String::from(random.pick(&[
            "https://", "http://", "https://", "file://", "", "HTTPS://", "https:/",
        ]));
        origin.push_str(random.pick(&[
            "",
            "127.0.0.1",
            "[::1]",
            "::1",
            "localhost",
            "[::]",
            "192.0.2.1",
            "xn--a",
            "d.example",
            "user@a",
            "x..y",
            "-abc",
            "0",
            "[::ffff:127.0.0.1]",
        ]));
        origin
            .push_str(random.pick(&["", "", ":", ":0", ":443", ":65536", ":65535", ":-1", ":00"]));
        origin.push_str(random.pick(&[
            "", "", "/", "//x", "/%2e", "/ú", "\\", "?x", "#a", "\r\n", "\0",
        ]));
        if i % 3 == 0 {
            let at = random.next() % (origin.len() + 1);
            if origin.is_char_boundary(at) {
                origin.insert(at, (i % 128) as u8 as char);
            }
        }
        let valid = trust::trust_valid_origin_url(origin.as_bytes(), true).unwrap();
        assert_eq!(valid, stock::validate_origin_url(&origin), "{i} {origin:?}");
        counts[2] += 1;
        accepted[1] += valid as usize;

        let mut key = String::new();
        for _ in 0..random.next() % 9 {
            key.push_str(random.pick(&[
                "", "_", "\0", "IP", "to", "ke", "N", "toKen", "phone", "PaSSworD", "é", "secret",
                "cooKIE", "USER_id", "usr", "Mail", "e", "\r\n", "İ", "🙂",
            ]));
        }
        let result = faults::del_tag(key.as_bytes())
            .unwrap()
            .then_some(())
            .ok_or("telemetry attribute key forbidden by schema PII exclusion");
        assert_eq!(
            result,
            stock::validate_telemetry_tag_key(&key),
            "{i} {key:?}"
        );
        counts[3] += 1;
        accepted[2] += result.is_ok() as usize;
    }
    let mut random = Seed(0xbf15_0ebe_dcda_7132);
    for i in 0..1_000_000 {
        let mut path = String::new();
        for j in 0..random.next() % 8 {
            if j > 0 {
                path.push('/');
            }
            path.push_str(random.pick(&[
                "", ".", "..", "...", "a", "here", ".a", ":", "\\", "\r\n", "a.b", "é", "🙂",
                "\u{80}", "\u{9f}", "\u{a0}",
            ]));
        }
        if i % 2 == 0 {
            path.push((i % 256) as u8 as char);
        }
        let valid = assets::del_path(path.as_bytes()).unwrap();
        assert_eq!(valid, check_asset_path(&path).is_ok(), "{i} {path:?}");
        let split=i%(path.len()+1);
        let mut carried=[0];
        let (prefix,tail)=path.as_bytes().split_at(split);
        let streamed=assets::del_path_window(&mut carried,prefix,false).unwrap()
            && assets::del_path_window(&mut carried,tail,true).unwrap();
        assert_eq!(streamed,valid,"{i} {path:?} split at {split}");
        counts[13]+=1;
        accepted[12]+=streamed as usize;
        counts[4] += 1;
        accepted[3] += valid as usize;

        let mut bytes = [0; 17];
        for b in &mut bytes {
            *b = random.next() as u8;
        }
        bytes[8] = if i % 3 == 0 { 1 } else { i as u8 };
        let id = u64::from_le_bytes(bytes[..8].try_into().unwrap()) ^ (i % 4 == 0) as u64;
        let mut time = [0];
        let value = match boot::del_marker(&bytes, id, &mut time).unwrap() {
            0 => None,
            1 => Some(None),
            2 => Some(Some(time[0])),
            _ => panic!("{i} {bytes:?}"),
        };
        assert_eq!(
            value,
            marker(bytes, BootId(id)).unwrap(),
            "{i} {bytes:?} {id}"
        );
        counts[5] += 1;
        accepted[4] += value.is_some() as usize;

        let raw = match i % 5 {
            0 => b".".as_slice(),
            1 => b"..".as_slice(),
            _ => &bytes[..random.next() % 18],
        };
        let listed = collection::del_entry(raw).unwrap();
        assert_eq!(listed, raw != b"." && raw != b"..", "{i} {raw:?}");
        counts[6] += 1;
        accepted[5] += listed as usize;
        assert_eq!(
            assets::del_length(&bytes[..8]).unwrap(),
            u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            "{i} {bytes:?}"
        );
        counts[14] += 1;
    }
    for i in 0..1_000_000 {
        let mut mask = || {
            let mut s = String::from(random.pick(&[
                "",
                "+",
                "-",
                "0x",
                "",
                "",
                "000000000000000000000000000000000",
            ]));
            for _ in 0..random.next() % 38 {
                s.push(b"0123456789ABCDEFabcdef"[random.next() % 22] as char);
            }
            if random.next() % 8 == 0 {
                s.push_str(random.pick(&["é", "g", "_", "\n", " ", "\0"]));
            }
            s
        };
        let host = stock::PlanFormatContract {
            format_version: 7,
            core_digest: String::new(),
            admitted_tables_mask: mask(),
            optional_table_digests: Default::default(),
        };
        let bundle = stock::PlanTableRequirements {
            format_version: 7,
            core_digest: String::new(),
            required_tables_mask: mask(),
            optional_table_digests: Default::default(),
        };
        let result = admission::check_plan_format_contract(&host, &bundle);
        assert_eq!(
            result,
            stock::check_plan_format_contract(&host, &bundle),
            "{i} {host:?} {bundle:?}"
        );
        counts[7] += 1;
        accepted[6] += result.is_ok() as usize;
    }
    use std::io::{Cursor, Seek, SeekFrom};
    let msg = Cursor::new(Vec::<u8>::new())
        .seek(SeekFrom::Current(-1))
        .unwrap_err();
    assert_eq!(
        msg.to_string(),
        "invalid seek to a negative or overflowing position"
    );
    let scalars=audit::readers(&mut counts,&mut accepted);
    audit::small_indexes(&mut counts,&mut accepted);
    // Every Unicode scalar in a known-invalid mask. Compare the entire
    // public refusal, including quoting, escape choices and hex digits.
    let mut host=stock::PlanFormatContract {
        format_version:7,core_digest:String::new(),admitted_tables_mask:"0".into(),
        optional_table_digests:Default::default(),
    };
    let mut bundle=stock::PlanTableRequirements {
        format_version:7,core_digest:String::new(),required_tables_mask:"0".into(),
        optional_table_digests:Default::default(),
    };
    let mut escaped=0;
    for c in char::MIN..=char::MAX {
        host.admitted_tables_mask.clear();
        bundle.required_tables_mask.clear();
        if (c as u32)%2==0 {
            host.admitted_tables_mask.extend(['!',c]);
        } else {
            host.admitted_tables_mask.push('0');
            bundle.required_tables_mask.extend(['!',c]);
        }
        let want=stock::check_plan_format_contract(&host,&bundle);
        assert!(want.is_err());
        assert_eq!(admission::check_plan_format_contract(&host,&bundle),want,"U+{:04X}",c as u32);
        escaped+=1;
    }
    assert_eq!(escaped,scalars);
    let indexes=audit::indexes();
    println!("{scalars}");
    println!("{escaped}");
    println!("{indexes:?}");
    println!("{counts:?}");
    println!("{accepted:?}");
    println!("{:?}",store_audit::exercise(1_000_000));
    println!("{:?}",boot_audit::exercise(1_000_000));
    println!("{}",config_audit::exercise(1_000_000));
    println!("{:?}",input_audit::exercise(1_000_000));
    println!("{:?}",record_audit::exercise(1_000_000));
    println!("{:?}",evolution_audit::exercise(1_000_000));
    println!("{:?}",queue_audit::exercise(1_000_000));
}
