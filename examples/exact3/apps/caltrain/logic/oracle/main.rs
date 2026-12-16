include!(env!("BENCH"));
#[path = "adapter/lib.rs"]
mod k;
#[path = "reference.rs"]
mod original;
fn reference(op: u32, size: u32) -> u32 {
    match op {
        0 => original::exact_logic_abi(),
        1 => original::exact_logic_stateless(),
        2 => {
            let p = original::exact_logic_alloc(size);
            unsafe { original::exact_logic_dealloc(p, size) };
            (p != 0) as u32
        }
        3 => unsafe { 1 - original::exact_logic_call(0, 0, size) },
        7 => unsafe { 1 - original::exact_logic_draw(0, 0, size) },
        _ => unreachable!(),
    }
}
fn main() {
    let cases = [
        (0, 0),
        (1, 0),
        (2, 0),
        (2, 1),
        (2, 16777216),
        (2, 16777217),
        (2, u32::MAX),
        (3, 0),
        (7, 0),
    ];
    let mode = std::env::args().nth(1);
    if mode.is_none() {
        for (i, (op, n)) in cases.into_iter().enumerate() {
            let result = reference(op, n);
            println!("pub fn test_cl_{i}() -> bool:\n  return cl_export(op:{op},session:0,ptr:0,size:{n})=={result}");
        }
    } else if mode.as_deref() == Some("compare") {
        let skip = std::env::var_os("SKIP_K").is_some();
        let mut count = 0;
        for (op, n) in cases
            .into_iter()
            .chain((1u32..1025).map(|x| (2, x.wrapping_mul(2654435761))))
        {
            let value = if skip { 0 } else { k::export(op, 0, 0, n) };
            assert_eq!(r9_answer(value, || reference(op,n)), reference(op, n));
            count += 1;
        }
        println!("matched {count} export decisions");
    } else {
        bench(100000, |k, i| {
            let op = (i & 1) as u32;
            std::hint::black_box(if k {
                k::export(op, 0, 0, 0)
            } else {
                reference(op, 0)
            });
        });
    }
}
