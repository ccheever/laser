pub(super) fn lo_command_compare() -> usize {
    let commands = lo_commands();
    let mut seed = 0x5ca11ab1effu64;
    let mut draw = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed ^ (seed >> 33)
    };
    for _ in 0..1_000_000 {
        let mut line = commands[draw() as usize % commands.len()].clone();
        if draw() % 2 == 0 {
            line.push_str(" && ");
            line.push_str(&commands[draw() as usize % commands.len()]);
        }
        if draw() % 3 == 0 {
            let at = draw() as usize % (line.len() + 1);
            if line.is_char_boundary(at) {
                let set = b"_ -&=+0/9X\t\n";
                line.insert(at, set[draw() as usize % set.len()] as char);
            }
        }
        let limit = draw() as usize % 4;
        let mut stock = Vec::new();
        let mut actual = Vec::new();
        let expected = lo_command_stock::run(&line, &mut |w| {
            stock.push(w.to_string());
            stock.len() <= limit
        });
        let value = lo_command(&line, |w| {
            actual.push(w.to_string());
            actual.len() <= limit
        });
        assert_eq!(actual, stock, "requests for {line:?}");
        assert_eq!(value, expected, "result of {line:?}");
    }
    1_000_000
}
