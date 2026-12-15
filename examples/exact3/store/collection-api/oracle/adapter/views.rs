pub fn generated() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    let fields = [
        field(19, Scalar::Signed, false),
        field(7, Scalar::Text, true),
        field(3, Scalar::Unsigned, false),
    ];
    let descriptor = Collection {
        fields: &fields,
        order: &[],
        ..QUESTION
    };
    let plan = Plan::with_served_position(&descriptor, 3)
        .unwrap()
        .bound_number_keys();
    let mut seed = 0xE2B1F65B47D08DDBu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for i in 0..1_000_000 {
        let n = next();
        let k = format!("{}", (n as i64) % 9_007_199_254_740_990);
        let mut rows = Vec::new();
        for j in 0..n % 5 {
            let x = next();
            let id = match x % 12 {
                0 => text(format!("{x}e-1")),
                1 => text("9007199254740992"),
                2 => text("01"),
                3 => Input::Boolean(false),
                4 => text("-0.00e999999"),
                5 => text((x as i32).to_string()),
                _ => text(k.clone()),
            };
            let name = match x % 9 {
                0 => text("missing option"),
                1 => some(Input::Boolean(true)),
                2 => some(text(format!("\0β\r\n{x}"))),
                3 => some(text("")),
                _ => Input::Option(None),
            };
            let mut r = vec![id, name];
            if i % 2 == 0 {
                r.push(text(j.to_string()));
            }
            if x % 13 == 0 {
                r.pop();
            }
            if x % 17 == 0 {
                r.push(text("extra"));
            }
            rows.push(if x % 31 == 0 {
                Input::List(r)
            } else {
                Input::Record(r)
            });
        }
        let input = if n % 47 == 0 {
            Input::Record(rows)
        } else {
            Input::List(rows)
        };
        let view = Borrowed(&input);
        let a = plan.convert(view);
        let b = plan.convert_flat(view);
        let mut buf = [0u8; 22];
        buf[3] = (i % 7) as u8;
        buf[4] = if i % 3 == 0 { i as u8 } else { (n % 2) as u8 };
        buf[5] = ((n >> 7) % 8) as u8;
        buf[6..14].copy_from_slice(&n.to_le_bytes());
        buf[14..].copy_from_slice(&n.to_be_bytes());
        let mut packet = &buf[..(n as usize % 23)];
        let vector = Vec::<Option<Value>>::read(&mut packet);
        let mut choice = &buf[4..];
        let option = Option::<Value>::read(&mut choice);
        writeln!(
            out,
            "{i} {n} {a:?} {b:?} {vector:?} {} {option:?} {}",
            packet.len(),
            choice.len()
        )
        .unwrap();
    }
}
