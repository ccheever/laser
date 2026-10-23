use key_encoder::{decode, encode, Value};

fn main() {
    const N: usize = 8000;
    let mut values = Vec::with_capacity(3 * N);
    for i in 0..N {
        values.push(Value::Int(i as i64 * 7919 - 4000));
        let text = (0..i % 50)
            .map(|position| if position % 7 == 6 { '\0' } else { 'a' })
            .collect();
        values.push(Value::String(text));
        values.push(if i % 3 != 0 {
            Value::Bool(i % 2 == 0)
        } else {
            Value::Null
        });
    }
    let mut bytes = Vec::new();
    encode(&values, &mut bytes);
    let decoded = decode(&bytes).expect("benchmark encoding must decode");
    assert_eq!(decoded, values, "benchmark round trip failed");
    println!("{}", bytes.len());
}
