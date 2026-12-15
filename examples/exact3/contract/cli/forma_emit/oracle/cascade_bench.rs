fn cascade_bench() {
    use std::hint::black_box;
    use std::time::Instant;
    let corpus = [
        ":root{--a: red;--b: green;--a: blue}",
        "html{--x:#fff!important}:root{--x:#111;--y:var(--x,black)}",
        ":root{--a:red;--b:blue}@media (prefers-color-scheme: dark){:root{--a:white;--b:blue}}",
        ".dark{--z: #000} :root{--empty: ;--ref: calc(var(--x) + 2)}",
        ":root{/*hello*/--a: 'x;y';--b: url(\"x\");--c: var(--b)}",
    ];
    let produce = |css: &str, k: bool| {
        if !k {
            return cascade_answer(css).into_bytes();
        }
        let mut buf = vec![0u8; css.len().max(256)];
        loop {
            match sheet(css.as_bytes(), &mut buf).unwrap() {
                -1 => buf.resize(buf.len() * 2, 0),
                n if n >= 0 => {
                    buf.truncate(n as usize);
                    return buf;
                }
                n => panic!("refused {css}: {n}"),
            }
        }
    };
    let mut capacity = [0; 2];
    let mut peak = [0; 2];
    for css in corpus {
        let answers = [produce(css, false), produce(css, true)];
        assert_eq!(answers[0], answers[1]);
        for (i, v) in answers.iter().enumerate() {
            capacity[i] += v.capacity();
            peak[i] = peak[i].max(v.capacity());
        }
    }
    println!(
        "capacity cascade {} {} {} {}",
        capacity[0], capacity[1], peak[0], peak[1]
    );
    for round in 0..15 {
        for arm in [round % 2, 1 - round % 2, 2] {
            let mut total = 0;
            let start = Instant::now();
            for _ in 0..40 {
                for css in corpus {
                    total += black_box(produce(black_box(css), arm == 1)).len();
                }
            }
            println!(
                "cascade {round} {} {} {total}",
                ["rust", "k", "control"][arm],
                start.elapsed().as_nanos()
            );
        }
    }
}
