fn unions() {
    let cases = [
        [
            "base\n",
            "main replaced the base\n",
            "base\nlane appended\n",
            "main replaced the base\nlane appended\n",
        ],
        ["a\n", "a\n", "a\n", "a\n"],
        ["a\n", "a\n", "b\n", "b\n"],
        ["a\n", "a\nb\n", "a\n", "a\nb\n"],
        ["a\n", "a\nb\n", "a\nc\n", "a\nb\nc\n"],
        ["a\n", "a\nb\n", "b\n", "a\nb\n"],
        ["a\nb\n", "a\nb\n", "a\nb\n", "b\na\n"],
        ["a\n", "a\n", "b\n", "a\n"],
        ["", "x\n", "x\n", "x\n"],
        ["", "z\ny\n", "a\n", "z\ny\na\nz\ny\n"],
        ["", "\0\t\r\\\"\n", "", ""],
        ["", "\u{0300}é\u{001f}🙂", "", ""],
        ["a", "b", "c", ""],
        ["b\n", "b\n", "b\n", "b\nb\n"],
        ["", "", "", ""],
        ["", "z\n", "y\n", "z\ny\na\n"],
    ];
    for [a, b, c, d] in cases {
        println!(
            "{}",
            serde_json::to_string(&(
                [a, b, c, d],
                check_union_lines(a, b, c, d).err().unwrap_or_default()
            ))
            .unwrap()
        );
    }
}
