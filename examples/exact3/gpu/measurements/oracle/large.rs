// Optional high-memory comparison. Reuse one allocation for both inputs.
// Run after check.sh with the same ABI and stock/adapt module copies.
#[path = "adapt/admission.rs"]
mod adapt;
#[path = "stock/admission.rs"]
mod stock;

fn main() {
    let mut record = String::with_capacity((1usize << 32) + 65536);
    let launch = "launch 1 cold - - ";
    record.push_str(launch);
    let page = "0".repeat(65536);
    for _ in 0..65536 {
        record.push_str(&page)
    }
    record.push_str("1.0000001");
    let expected = stock::launches(&record)[0][0].unwrap();
    let actual = adapt::launches(&record)[0][0].unwrap();
    assert_eq!(expected.submission.to_bits(), actual.submission.to_bits());
    assert_eq!(expected.whole, actual.whole);
    println!("launch {} {:?}", record.len(), actual);
    record.clear();
    record.push_str("held\t2\tsteady\tnot read: before\r\n# block\t1\theavy\tfree\tvulkan\t1\t");
    for _ in 0..65536 {
        record.push_str(&page)
    }
    record.push_str("\nheld\t1\theavy\tnot read: after");
    let expected = format!("{:?}", stock::work(&record));
    let actual = format!("{:?}", adapt::work(&record));
    assert!(expected.contains("before") && expected.contains("after"));
    assert_eq!(expected, actual);
    println!("work {} matched all six slots", record.len());
}
