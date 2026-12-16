// Include packet construction, dispatch on completion and unpacking.
// Both arms start with owned tokens and diagnostics and return owned rows.
type Retry = (bool, Vec<Token>, Vec<String>, Vec<(String, String)>);

fn retry_work(n: usize, k: bool) -> Retry {
    let first = 17;
    let tokens = (0..n)
        .map(|i| Token {
            name: format!("ink{i}"),
            value: "#ABCDEF".into(),
            fixed: i % 2 == 0,
            note: None,
        })
        .collect::<Vec<_>>();
    let said = (0..n / 3)
        .map(|i| Refusal {
            line: (i % 7 != 0).then_some(first + i),
            id: if i % 4 == 0 { "forma-scheme-fixed" } else { "bad" }.into(),
            message: "not available".into(),
            shown: format!("line {i}"),
        })
        .collect::<Vec<_>>();
    if !k {
        return retry_original(first, tokens, said);
    }
    let mut refused = Vec::new();
    let mut header = vec![0; 48];
    header[0] = 1;
    header[44..].copy_from_slice(&[11, 34, 1, b'I']);
    let (again, next, outside) = next_css(header, first, &tokens, &said, &mut refused);
    (again, next, outside, refused)
}

fn retry_capacity(result: &Retry) -> usize {
    let (_, tokens, outside, refused) = result;
    tokens.capacity() * size_of::<Token>()
        + outside.capacity() * size_of::<String>()
        + refused.capacity() * size_of::<(String, String)>()
        + tokens.iter().map(|t| t.name.capacity() + t.value.capacity()).sum::<usize>()
        + outside.iter().map(String::capacity).sum::<usize>()
        + refused.iter().map(|(a, b)| a.capacity() + b.capacity()).sum::<usize>()
}

fn retry_bench() {
    use std::hint::black_box;
    use std::time::Instant;
    let sizes = [0, 2, 8, 32];
    let mut total = [0; 2];
    let mut peak = [0; 2];
    for n in sizes {
        let answers = [retry_work(n, false), retry_work(n, true)];
        let [a, b] = &answers;
        assert_eq!((&a.0, a.1.len(), &a.2, &a.3), (&b.0, b.1.len(), &b.2, &b.3));
        for (x, y) in a.1.iter().zip(&b.1) {
            assert_eq!(
                (&x.name, &x.value, x.fixed, x.note),
                (&y.name, &y.value, y.fixed, y.note)
            );
        }
        for (i, answer) in answers.iter().enumerate() {
            let bytes = retry_capacity(answer);
            total[i] += bytes;
            peak[i] = peak[i].max(bytes);
        }
    }
    println!("capacity retry {} {} {} {}", total[0], total[1], peak[0], peak[1]);
    for round in 0..15 {
        for arm in [round % 2, 1 - round % 2, 2] {
            let mut rows = 0;
            let start = Instant::now();
            for _ in 0..100 {
                for n in sizes {
                    let answer = black_box(retry_work(black_box(n), arm == 1));
                    rows += answer.1.len() + answer.2.len() + answer.3.len();
                }
            }
            println!(
                "retry {round} {} {} {rows}",
                ["rust", "k", "control"][arm],
                start.elapsed().as_nanos()
            );
        }
    }
}
