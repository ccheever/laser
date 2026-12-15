fn changes() {
    use exact_session_host::BuildInput;
    for (before, after) in [
        ("a\n0.4\n", "a\n0.6\n"),
        ("a", "ab"),
        ("ab", "a"),
        ("é", "ê"),
        ("a\nb", "a\nx\nb"),
        ("same", "same"),
        ("opacity=0.4", "opacity=0.6"),
        ("", "🌳"),
        ("ab\ncd", "az\nd"),
        ("🌳", "🌷"),
    ] {
        let input = BuildInput::changed("app.contract", before, after);
        println!("{}", json!(["range", before, after, input]));
    }
    let target = "web/publication";
    let mut current = build::launched(target.into(), "a".repeat(64));
    println!(
        "{}",
        json!(["build", 0, "", "a".repeat(64), null, false, current])
    );
    let file = BuildInput::changed("app.contract", "opacity=0.4", "opacity=0.6");
    for (index, input) in [
        file,
        None,
        Some(BuildInput {
            file: "a\n\".forma".into(),
            range: None,
        }),
        Some(BuildInput {
            file: "app.forma".into(),
            range: Some([1, 11, 1, 12]),
        }),
    ]
    .into_iter()
    .enumerate()
    {
        let reopened = index % 2 == 1;
        let key = if index==0 {"b".repeat(64)} else {format!("{:064x}", index + 1)};
        let old = current.key.clone();
        build::edited(&mut current, key.clone(), input.clone(), reopened);
        println!(
            "{}",
            json!(["build", 1, old, key, input, reopened, current])
        );
        build::reused(&mut current);
        println!("{}", json!(["build", 2, key, "", null, false, current]));
    }
}
