"""Observe branches of Resources::hash on actual core fixtures in a scratch tree."""
from pathlib import Path
import sys

src = Path(sys.argv[1])/'game/core/src/resources.rs'
source = src.read_text()
for original, instrumented in [
    ('        if content && !rehash {', '''        let memo = cell.get();
        let paged = self.slots[slot].paged_hash.is_some();
        let present = self.slots[slot].value.try_borrow().is_ok_and(|v| v.is_some());
        let record = |branch: u32, digest: u64, bytes: usize| {
            if let Some(path) = std::env::var_os("GC_HASH_LOG") {
                use std::io::Write;
                let mut output = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                writeln!(output, "{} {} {} {} {} {} {} {} {} {}", content as u8, cached as u8,
                         rehash as u8, paged as u8, memo.is_some() as u8, present as u8,
                         memo.unwrap_or_default(), branch, digest, bytes).unwrap();
            }
        };
        if content && !rehash {'''),
    ('            return cell.get().expect("sealed content has a digest");',
     '''            record(1, cell.get().unwrap(), 0);
            return cell.get().expect("sealed content has a digest");'''),
    ('            return hash;\n        }\n        if let Some(hash) = self.slots[slot].paged_hash',
     '''            record(2, hash, 0);
            return hash;
        }
        if let Some(hash) = self.slots[slot].paged_hash'''),
    ('                return digest;', '''                record(3, digest, 0);
                return digest;'''),
    ('        cell.set(Some(hash.finish()));', '''        record(4, hash.finish(), scratch.as_bytes().len());
        cell.set(Some(hash.finish()));'''),
]:
    assert source.count(original)==1, original
    source = source.replace(original,instrumented)
src.write_text(source)
