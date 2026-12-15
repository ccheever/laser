fn rows() -> [Carrier; 8] {
    use Carrier::*;
    [Method, ConstantHeader, ArgumentHeader, SecretHeader, EmptyBody, JsonBody, GraphqlBody, Pointer]
}

fn main() {
    for (i, item) in rows().into_iter().enumerate() {
        println!("{}\t{}", i, carrier(item).err().unwrap_or(""));
    }
}
