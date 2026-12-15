use super::*;
use web::{read_selector, run_file, Selector};

// Record both successful calls and early returns. The expected work
// comes from the original native thread-local meter for each operation.
fn charge(i: usize, event: u32, b: &[u8], expected: u64) {
    codecs::case("charge", i);
    println!("\tvar meter: FixedArray[u64, 1]=fixed_new()\n\tmeter[0]=13");
    let end = b.iter().rposition(|&x| x != 0).map_or(0, |p| p + 1);
    let sz = b.len().max(1);
    println!("\tvar data: FixedArray[u8, {sz}]=fixed_new()");
    if b.len() >= 4096 {
        for (j, v) in b.iter().enumerate() {
            if *v != 0 {
                println!("\tdata[{j}]={v}");
            }
        }
    } else if end != 0 {
        println!(
            "\tlet copied=sa_copy(edit dst: data.as_mut_slice(), pos: 0, src: {})",
            literal(&b[..end])
        );
    }
    println!("\tif not sw_crc_work(event: {event}, b: data.as_slice().take({}), edit meter: meter.as_mut_slice()): return false",b.len());
    println!(
        "\treturn sw_take_crc32_bytes(edit meter: meter.as_mut_slice())=={}",
        13 + expected
    );
}

pub fn tests(slot: impl Fn(bool) -> Vec<u8>, slots: impl Fn() -> Vec<u8>) {
    web::take_crc32_bytes();
    let selector = web::selector_bytes(Selector {
        partition: 1,
        store: 4,
    });
    charge(0, 1, &[], web::take_crc32_bytes());
    let run = web::run_header(4, 2, true);
    charge(1, 1, &[], web::take_crc32_bytes());
    let root = slot(false);
    charge(2, 2, &[], web::take_crc32_bytes());
    let head = slot(true);
    charge(3, 2, &[], web::take_crc32_bytes());
    let all = slots();
    web::take_crc32_bytes();
    let mut i = 4;
    for (event, b) in [(3, selector), (4, run), (5, root), (6, head), (7, all)] {
        for at in [0, 8, 12, 16, 19, 53, b.len() - 1, b.len(), b.len() + 1] {
            let mut mutated = b.clone();
            if at < b.len() {
                mutated[at] ^= 1;
            }
            if at > b.len() {
                mutated.pop();
            }
            match event {
                3 => {
                    let _ = read_selector(&mutated);
                }
                4 => {
                    let _ = run_file(&mutated, 4, 2, true);
                }
                5 => {
                    let _ = web::read_root(&mutated);
                }
                6 => {
                    let _ = web::read_head(&mutated, 0x5107e);
                }
                _ => {
                    let _ = web::read_slots(&mutated, 0x5107e);
                }
            }
            charge(i, event, &mutated, web::take_crc32_bytes());
            i += 1;
        }
    }
    codecs::case("readwork", 0);
    println!("\tvar totals: FixedArray[u64, 3]=fixed_new()");
    for (form, n) in [(0, 13), (1, 16), (2, 512), (1, 48), (0, 0)] {
        let charge = work(form, n);
        println!("\tif sw_read_work(form: {form}, bytes: {n}, edit totals: totals.as_mut_slice())!={charge}: return false");
    }
    let counts = READ_BYTES.take();
    for (j, n) in counts.iter().enumerate() {
        println!("\tif totals[{j}]!={n}: return false");
    }
    println!("\treturn true");
    for (i, data) in [vec![], random(16), random(79)].iter().enumerate() {
        let mut sum = format::Checksum::default();
        sum.update(data);
        let expected = sum.finish();
        codecs::case("finish", i);
        println!("\treturn sw_finish({})=={expected}", !expected);
    }
    corrupt();
}

include!(env!("SW_WORK"));

fn corrupt() {
    for (i, (table, index)) in [(0, 0), (15, 255), (3, 21)].into_iter().enumerate() {
        let mut wide = Wide::new();
        wide.corrupt(table, index);
        let Wide::Tables(t) = wide else {
            unreachable!()
        };
        codecs::case("corrupt", i);
        println!("\tvar t: FixedArray[u32, 4096]=fixed_new()");
        println!("\tif not sw_wide_new(edit tables: t.as_mut_slice()): return false");
        println!("\tif not sw_corrupt(edit tables: t.as_mut_slice(), table: {table}, index: {index}): return false");
        println!("\treturn t[{}]=={}", table * 256 + index, t[table][index]);
    }
}
