use exact_cli::{help, spec, table};
use std::hint::black_box;
use std::time::Instant;
mod matched;
#[path = "adapter/pack.rs"]
mod pack;

mod k {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}

fn render(data: &[u8], row: u32) -> String {
    let n = k::xcli_verb(data, row, &mut []).unwrap();
    let mut buf = vec![0; n as usize];
    assert_eq!(k::xcli_verb(data, row, &mut buf).unwrap(), n);
    String::from_utf8(buf).unwrap()
}

fn main() {
    let (data, rows) = pack::Loan::table(table::OPERATIONS);
    let method = std::env::args().nth(1).unwrap();
    let call = |i: usize| {
        let op = black_box(&table::OPERATIONS[i]);
        match method.as_str() {
            "matched" => matched::verb(op),
            "rust" => help::verb(op),
            "prepared" => render(black_box(&data.0), rows[i]),
            "project" => {
                let (loan, row) = pack::Loan::single(op);
                render(&loan.0, row)
            }
            _ => unreachable!(),
        }
    };
    for (i, op) in table::OPERATIONS.iter().enumerate() {
        assert_eq!(call(i), help::verb(op));
    }
    let start = Instant::now();
    let mut bytes = 0;
    for _ in 0..100 {
        for i in 0..rows.len() {
            bytes += black_box(call(i)).len();
        }
    }
    println!(
        "{} {} {} {}",
        start.elapsed().as_nanos(),
        bytes,
        rows.len(),
        data.0.len()
    );
}
