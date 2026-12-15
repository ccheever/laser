fn wire_value(a: &mut Vec<u32>, v: &CalcValue) {
    match v {
        CalcValue::Linear(e) => {
            a.push(0);
            a.extend(k::expr(*e));
        }
        CalcValue::Number(n) => {
            a.push(1);
            a.extend(k::bits(*n));
            a.extend([0; 5]);
        }
        CalcValue::Compare(c) => wire_op(a, c.operation, &c.arguments),
    }
}
fn wire_op(a: &mut Vec<u32>, operation: Operation, args: &[CalcValue]) {
    let code = match operation {
        Operation::Function(f) => 2 + f as u32,
        Operation::Binary(op) => 5 + op as u32,
    };
    a.push(code | ((args.len() as u32) << 8));
    a.extend([0; 7]);
    for v in args {
        wire_value(a, v)
    }
}
fn program(v: &CalcValue, prefix: &[u32]) -> Vec<u32> {
    let mut a = prefix.to_vec();
    wire_value(&mut a, v);
    a
}
fn validation(op: Operation, args: &[CalcValue]) -> Vec<u32> {
    let mut a = vec![10];
    wire_op(&mut a, op, args);
    a
}
