use contract_syntax::ast;
mod binds;
mod corpus;
mod locations;
mod probe;
mod vectors;

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "vectors" => vectors::main(),
        "locations" => locations::main(),
        "binds" => binds::main(),
        "probe" => probe::main(),
        "corpus" => corpus::main(),
        _ => panic!("unknown oracle"),
    }
}
