// Replays the committed vectors (oracle/collect.py) against the K library.
// No reader logic is here: it hands each input to one K export and compares
// every returned byte, status and count with what the Rust reader answered.
include!(env!("KABI"));
use std::io::Read;

struct In<'a>(&'a [u8]);
impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn u8(&mut self) -> u8 { self.take(1)[0] }
    fn u32(&mut self) -> u32 { u32::from_le_bytes(self.take(4).try_into().unwrap()) }
    fn u64(&mut self) -> u64 { u64::from_le_bytes(self.take(8).try_into().unwrap()) }
}

fn files(r: &mut In, count: u32) -> (Vec<u8>, Vec<u8>, Vec<u32>, Vec<u8>) {
    let (mut data, mut names, mut sizes, mut slots) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _ in 0..count {
        let (m, z) = (r.u32(), r.u32());
        let key = r.take(m as usize);
        let content = r.take(z as usize);
        if key == b"0" { slots = content.to_vec(); }
        names.extend(key);
        data.extend(content);
        sizes.extend([m, z]);
    }
    (data, names, sizes, slots)
}

fn main() {
    let mut bytes = Vec::new();
    std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap().read_to_end(&mut bytes).unwrap();
    let mut r = In(&bytes);
    let mut count = [0u32; 5];
    let mut case = 0;
    while !r.0.is_empty() {
        case += 1;
        let tag = r.u8();
        count[tag as usize] += 1;
        match tag {
            1 => {
                let (d, n, code, m) = (r.u32(), r.u32(), r.u32(), r.u32());
                let dir: Vec<u32> = (0..d).map(|_| r.u32()).collect();
                let input = r.take(n as usize);
                let want = r.take(m as usize);
                let mut dst = vec![0x77; m as usize + 1];
                assert_eq!(sr_read(input, &dir, &mut dst), Ok(code), "numbered case {case}");
                assert!(dst[..m as usize] == *want && dst[m as usize] == 0x77, "numbered case {case}: bytes differ");
                if code == 1 {
                    let mut short = vec![0x77; m as usize - 1];
                    assert_eq!(sr_read(input, &dir, &mut short), Ok(21), "numbered case {case}: short destination");
                }
            }
            2 => {
                let (mode, code, calls, n, length, nfiles) = (r.u32(), r.u32(), r.u32(), r.u32(), r.u32(), r.u32());
                let selector = r.take(64);
                let want = r.take(n as usize);
                let prior = r.take(length as usize);
                let (data, names, sizes, slots) = files(&mut r, nfiles);
                let mut dst = vec![77u8; n as usize + 1];
                let got = match mode {
                    2 => sr_directory(&data, &names, &sizes, &mut dst).unwrap(),
                    3 => {
                        let mut progress = [0u32; 2];
                        let (mut replaced, mut got, mut reads) = (false, 0, 1);
                        while reads < 4 {
                            reads += 1;
                            let previous = if replaced { &slots[..] } else { prior };
                            got = sr_moving(7, 0, selector, previous, &data, &names, &sizes, 2, &mut progress, &mut dst).unwrap();
                            if got == 24 { replaced = true; }
                            if got != 24 && got != 23 { break; }
                        }
                        assert_eq!(reads, calls, "image case {case}: reads");
                        got
                    }
                    _ => sr_native(7, 0, selector, &data, &names, &sizes, mode, &mut dst).unwrap(),
                };
                assert_eq!(got, code, "image case {case} (mode {mode})");
                assert!(dst[..n as usize] == *want && dst[n as usize] == 77, "image case {case}: bytes differ");
            }
            3 => {
                let sl = r.u32();
                let sel = r.take(sl as usize).to_vec();
                let n = r.u32();
                let slots = r.take(n as usize);
                let ok = r.u8() != 0;
                let want: Vec<u64> = (0..16).map(|_| r.u64()).collect();
                let mut dst = [0u64; 16];
                assert_eq!(sr_native_head(&sel, slots, &mut dst).unwrap(), ok, "head case {case}");
                if ok { assert_eq!(dst.to_vec(), want, "head case {case}"); }
            }
            4 => {
                let (lo, hi, file, from) = (r.u64(), r.u64(), r.u64(), r.u64());
                let n = r.u32();
                let b = r.take(n as usize);
                let (kind, status, end, clean) = (r.u32(), r.u32(), r.u64(), r.u64());
                let v = r.u32();
                let view = r.take(v as usize);
                let mut result = [0u64; 3];
                let mut first = vec![0u8; view.len().max(1)];
                let got = sr_native_log_end(lo, hi, file, from, b, &mut result, &mut first).unwrap();
                assert_eq!(got, status, "log end case {case}");
                if kind == 1 { assert_eq!((result[0], result[1]), (end, clean), "log end case {case}"); }
                if kind == 2 {
                    assert_eq!(result[2], view.len() as u64, "log end case {case}: view");
                    assert!(first[..view.len()] == *view, "log end case {case}: view bytes");
                }
            }
            t => panic!("unknown tag {t}"),
        }
    }
    println!("{case} committed vectors matched (numbered {}, images {}, heads {}, log ends {})", count[1], count[2], count[3], count[4]);
}
