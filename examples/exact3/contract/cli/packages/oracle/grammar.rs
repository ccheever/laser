struct Seed(u64);

impl Seed {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as u32
    }
    fn pick<'a, T>(&mut self, options: &'a [T]) -> &'a T {
        &options[self.next() as usize % options.len()]
    }
    fn name(&mut self) -> String {
        let head = *self.pick(&[
            "",
            "a",
            "A_",
            "ü",
            "👀",
            "☃",
            "/",
            "@exact/",
            "z",
            "a\n",
            "'",
            "\0",
            "x\\",
            "日本語",
            " ",
            ".",
            "..",
        ]);
        let n = self.next();
        if n & 7 == 0 {
            head.to_owned()
        } else {
            format!("{head}{:x}", n % 0x10000)
        }
    }
    fn ty(&mut self) -> String {
        let mut t = self
            .pick(&[
                "number",
                "bytes",
                "string",
                "string|bytes",
                "A",
                "bool",
                "unit",
                "handler",
                "handle<X>",
                "json<string>",
                "json<bytes>",
                "shape-name",
                "enum<a|b>",
                "enum<a|>",
                "color",
                "strings-key",
                "any",
                "",
            ])
            .to_string();
        for _ in 0..self.next() % 7 {
            t = match self.next() % 10 {
                0 => format!("option<{t}>"),
                1 => format!("{t}[]"),
                2 => format!("json<{t}>"),
                3 => format!("enum<{}|{t}>", self.name()),
                4 => format!("{t}\n"),
                5 => format!("option<{t}"),
                6 => format!("\u{2003}{t}\u{85}"),
                7 => format!("{}{}", t, char::from_u32(self.next() % 128).unwrap()),
                8 => format!("{t}{}", self.name()),
                _ => format!("option<{t}[]>"),
            }
        }
        t
    }
}

fn permission_inputs(s: &mut Seed) -> Vec<Value> {
    let word = s.name();
    let names = ["", "b", "a", word.as_str()];
    let mut rows = Vec::new();
    for _ in 0..s.next() % 5 {
        let name = s.pick(&names);
        let target = *s.pick(&["t", "u", "", word.as_str()]);
        let next = s.pick(&names);
        let a = s.pick(&names);
        rows.push(match s.next() % 7 {
            0 => json!({"name":name,"grantedBy":next}),
            1 => json!({"name":name,"requires":{(target):[next,a]}}),
            2 => json!({"name":name,"grantedBy":next,"requires":{(target):[false,a],"ios":[next]}}),
            3 => json!({"name":false,"requires":{"":null}}),
            4 => json!(null),
            5 => json!({"name":name,"grantedBy":false,"requires":{"t":[a]}}),
            _ => json!({"name":name,"requires":{"t":[next],"u":[a]}}),
        });
    }
    rows
}
