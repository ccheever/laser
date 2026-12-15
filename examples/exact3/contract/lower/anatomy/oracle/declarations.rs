pub fn declaration_cases() {
    let file = contract_syntax::parse("component Demo:\n  view\n    column\n").unwrap();
    let words = [
        "", "first", "next", "Bad", "other", "space", "colour", "paint",
    ];
    let mut names = Vec::new();
    let mut data = Vec::new();
    for word in words {
        names.extend([data.len() as u32, word.len() as u32]);
        data.extend_from_slice(word.as_bytes());
    }
    let span = |i| Span::at(i, 1, 2, 0);
    for ids in [vec![], vec![1], vec![1, 2], vec![3, 2, 1]] {
        for groups in [vec![5, 7], vec![6, 5, 6]] {
            for m in [
                vec![],
                vec![0, 1, 1],
                vec![1, 1, 0],
                vec![4, 1, 1],
                vec![1, 1, 1, 2, 1, 1],
                vec![1, 1, 1, 1, 2, 1],
                vec![1, 1, 0, 2, 1, 1, 1, 2, 1],
                vec![1, 1, 1, 2, 2, 1, 1, 2, 1],
                vec![0, 1, 1, 1, 1, 1, 2, 2, 0],
                vec![3, 1, 1, 3, 1, 1, 4, 3, 1],
            ] {
                let mut c = file.components[0].clone();
                let mut parts = Vec::new();
                let mut keys = Vec::new();
                for (i, &id) in ids.iter().enumerate() {
                    parts.extend([id as u32, keys.len() as u32, groups.len() as u32]);
                    c.anatomy.parts.push(PartDecl {
                        name: words[id].into(),
                        span: span(10 + i as u32),
                        groups: groups
                            .iter()
                            .map(|&key| {
                                keys.push(key as u32);
                                (words[key].into(), span(29 + keys.len() as u32))
                            })
                            .collect(),
                    });
                }
                for (i, mark) in m.chunks_exact(3).enumerate() {
                    c.anatomy.marks.push(Mark {
                        part: words[mark[0] as usize].into(),
                        span: span(60 + i as u32),
                        node: span(100 + mark[1]),
                        own: mark[2] != 0,
                    });
                }
                let mut want = vec![];
                for error in check(&c, &file) {
                    let line = error.span.line;
                    let s = &error.message;
                    let code = if error.id == "lower-anatomy-group" {
                        8
                    } else if s.contains("lower-case word") {
                        7
                    } else if s.contains("names no node") {
                        9
                    } else if s.contains("non-empty string") {
                        1
                    } else if s.contains("slot fill") {
                        2
                    } else if s.contains("named both") {
                        3
                    } else if s.contains("two nodes") {
                        4
                    } else if s.contains("declares no part") {
                        6
                    } else {
                        panic!("{s}")
                    };
                    want.extend([code, line]);
                }
                println!("declarations\t{data:?}\t{names:?}\t{parts:?}\t{keys:?}\t{m:?}\t{want:?}");
            }
        }
    }
}
