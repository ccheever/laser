use super::*;
use exact_store_api::{Batch, Operation::*};
use journal::Files;

// Delegate the exact row operations and capture edits before ordering.
// Buffer index order is different when an edit gets its own buffer.
#[derive(Default)]
pub(crate) struct Rows {
    inner: rows::Rows,
    edits: Vec<u8>,
}
impl std::ops::Deref for Rows {
    type Target = rows::Rows;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl std::ops::DerefMut for Rows {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl Rows {
    pub(crate) fn gather(&mut self, index: usize, key: usize, value: Option<usize>) {
        let held = &self.inner.buffers[index];
        let edit = &held[held.len() - key - value.unwrap_or(0)..];
        let (k, v) = edit.split_at(key);
        format::encode_entry(&mut self.edits, k, value.map(|_| v));
        self.inner.gather(index, key, value);
    }
}

fn run(i: usize, b: Vec<u8>, fault: u32) {
    let mut files = Files {
        slots: [Some(b), None],
        ..Default::default()
    };
    let head = log::head(&mut files, 0, false).unwrap().unwrap();
    files.calls.clear();
    files.offsets.clear();
    if fault != 0 {
        files.fault = Some((0, fault));
    }
    let answer = log::validate(&mut files, 0, &head);
    codecs::case("scan", i);
    println!("\tvar s: FixedArray[u64, 43]=fixed_new()\n\tvar fields: FixedArray[u8, 28]=fixed_new()\n\tvar t: FixedArray[u32, 4096]=fixed_new()");
    println!(
        "\ts[2]={}\n\ts[4]={}\n\ts[14]={}",
        head.first,
        log::previous(&head),
        head.extent
    );
    println!("\tvar op=sw_log_validate(edit s: s.as_mut_slice(), token: 0, status: 0, data: b\"\", edit fields: fields.as_mut_slice(), tables: t.as_slice().take(0))");
    assert!(files.calls.len() <= 1);
    println!("\tvar count: u64=0\n\tvar sum: u32=0");
    if let Some((_, file, len, status, data)) = files.calls.first() {
        assert_eq!(*file, 0);
        println!(
            "\tif op!=1 or s[12]!={} or s[13]!={len} or s[6]!=1: return false",
            files.offsets[0]
        );
        println!(
            "\tlet data={}\n\tvar entry: FixedArray[u8, 16384]=fixed_new()\n\tvar h: FixedArray[u8, 6]=fixed_new()",
            literal(data)
        );
        println!("\top=sw_log_validate(edit s: s.as_mut_slice(), token: 1, status: {status}, data:, edit fields: fields.as_mut_slice(), tables: t.as_slice().take(0))");
        println!("\tvar status: u32=0\n\twhile op==2 or op==3:\n\t\tlet token=s[6]\n\t\tif op==3:\n\t\t\tif not sw_wide_new(edit tables: t.as_mut_slice()): return false\n\t\telse:\n\t\t\tlet n=as_u32(s[31])\n\t\t\tif not sw_log_row(s: s.as_slice(), data:, edit dst: entry.as_mut_slice().take_mut(n)): status=12\n\t\t\tlet header=sw_entry_header(key_len: as_u32(s[29]), value_len: as_u32(s[30]), deleted: s[30]==as_u64(SW_NONE), edit dst: h.as_mut_slice())\n\t\t\tsum=sw_checksum(prior: sum, bytes: h.as_slice())\n\t\t\tsum=sw_checksum(prior: sum, bytes: entry.as_slice().take(n))\n\t\t\tcount+=1\n\t\top=sw_log_validate(edit s: s.as_mut_slice(), token:, status:, data:, edit fields: fields.as_mut_slice(), tables: t.as_slice())");
    }
    match answer {
        Err(e) => println!("\treturn op=={}", records::status(e)),
        Ok((log, rows, keep)) => {
            println!("\tif op!=4 or s[5]!={keep}: return false");
            for (j, v) in records::fields(log).iter().enumerate() {
                println!("\tif s[{j}]!={v}: return false");
            }
            let original = rows.buffers.iter().flatten().copied().collect::<Vec<_>>();
            let mut raw = &rows.edits[..];
            let mut delivered = Vec::new();
            while !raw.is_empty() {
                let (k, v) = format::decode_entry(&mut raw).unwrap();
                delivered.extend(k);
                delivered.extend(v.unwrap_or_default());
            }
            if original != delivered {
                println!("\t// storage order differs in case {i}");
            }
            let raw = &rows.edits;
            println!(
                "\treturn count=={} and sum=={}",
                rows.entries,
                format::checksum(&[&raw])
            );
        }
    }
}

fn batch(n: usize) -> Batch {
    Batch::new([
        Put(vec![1], random(n)),
        Delete(vec![4]),
        Put(vec![8], vec![]),
    ])
    .unwrap()
}

fn append(b: &mut Vec<u8>, log: &mut log::Log, n: usize) {
    let (frame, crc, bytes) = log::encode(&batch(n), log, log.number + 1);
    b.extend(frame);
    log.number += 1;
    log.previous = crc;
    log.record_bytes += bytes;
    log.end = b.len() as u64;
}

pub fn tests() {
    let mut files = Files::default();
    let start = log::initialize(&mut files, 0, 9, 10).unwrap();
    let empty = files.slots[0].take().unwrap();
    let mut i = 0;
    let mut add = |b| {
        run(i, b, 0);
        i += 1;
    };
    add(empty.clone());
    let mut b = empty.clone();
    let mut log = start;
    append(&mut b, &mut log, 17);
    add(b.clone());
    let first = b.clone();
    for at in [0, 1, 7, 12, 24, 27, 28, 30, 44, 68, 69] {
        add(b[..4096 + at].to_vec());
    }
    for at in [0, 4, 8, 16, 24, 28, 31, 34, 41, 68] {
        let mut bad = b.clone();
        bad[4096 + at] ^= 1;
        add(bad);
    }
    for at in [8, 16, 24, 28, 30, 38] {
        let mut bad = b.clone();
        bad[4096 + at] ^= 0xe0;
        let end = bad.len() - 4;
        let crc = format::checksum(&[&bad[4096..end]]);
        bad[end..].copy_from_slice(&crc.to_le_bytes());
        add(bad);
    }
    let mut invalid = b.clone();
    invalid[4124..4126].fill(0);
    let end = invalid.len() - 4;
    let crc = format::checksum(&[&invalid[4096..end]]);
    invalid[end..].copy_from_slice(&crc.to_le_bytes());
    add(invalid);
    append(&mut b, &mut log, 53);
    add(b.clone());
    b.resize(8192, 0);
    add(b.clone());
    b[8188] = 1;
    add(b.clone());
    b[8188] = 0;
    log.end = 8192;
    log.through = log.number;
    append(&mut b, &mut log, 6);
    add(b.clone());
    b[4096] ^= 1;
    add(b);
    let mut aligned = first.clone();
    aligned.resize(8192, 0);
    let mut near = log::Log {
        end: 8192,
        number: 11,
        through: 9,
        ..start
    };
    append(&mut aligned, &mut near, 15);
    add(aligned);
    let mut wide = empty.clone();
    let mut l = start;
    append(&mut wide, &mut l, 4200);
    add(wide.clone());
    wide[8192] = 2;
    add(wide);
    for n in [4017, 4034, 4042] {
        let mut split = empty.clone();
        let mut log = start;
        append(&mut split, &mut log, n);
        append(&mut split, &mut log, 9);
        add(split);
    }
    let root =
        std::path::Path::new(env!("LANE_ROOT")).join("rust/store/web/tests/fixtures/format-1");
    for image in fixture::IMAGES {
        let mut files = std::fs::read_dir(root.join(image))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect::<Vec<_>>();
        files.sort();
        for path in files {
            let bytes = fixture::decode(&std::fs::read_to_string(path).unwrap());
            if bytes.len() >= 4096 && format::kind(&bytes) == Ok(2) {
                add(bytes);
            }
        }
    }
    for fault in 1..=5 {
        run(i, first.clone(), fault);
        i += 1;
    }
}
