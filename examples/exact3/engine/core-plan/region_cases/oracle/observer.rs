// This runs in the second, observed copy only. The native integration tests
// use their original files and their original assertions.
macro_rules! assert_eq {
    ($a:expr, $b:expr $(, $($message:tt)*)?) => {
        match (&$a, &$b) {
            (got, want) => {
                println!("@eq\t{}\t{:?}", line!(), got);
                std::assert_eq!(*got, *want $(, $($message)*)?);
            }
        }
    }
}

macro_rules! assert {
    ($condition:expr $(, $($message:tt)*)?) => {{
        let observed = $condition;
        println!("@assert\t{}\t{}", line!(), observed);
        std::assert!(observed $(, $($message)*)?);
    }}
}

fn input(p: &exact_plan::Plan) {
    use std::fmt::Write;
    let mut s = String::new();
    for byte in p.encode() {
        write!(s, "{byte:02x}").unwrap();
    }
    println!("@plan\t{s}");
    for body in p.slots.iter().map(|row| row.init)
        .chain(p.derives.iter().map(|row| row.body))
        .chain(p.actions.iter().map(|row| row.body)) {
        let code = p.code(body);
        match exact_core_eval::lower(code) {
            Ok(steps) => steps_observed(code, &steps),
            Err(e) => println!("@lower_error\t{code:?}\t{e:?}"),
        }
    }
}

fn steps_observed(code: &[u8], steps: &[exact_core_eval::Step]) {
    use std::fmt::Write;
    let mut data = String::new();
    for byte in code {
        write!(data, "{byte:02x}").unwrap();
    }
    data.push('\t');
    for step in steps {
        write!(data, "{:08x}{:016x}", step.pc, step.operand).unwrap();
    }
    println!("@steps\t{data}");
}
