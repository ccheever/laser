const WINDOWS: &[(&str, &str)] = &[
    ("abc🌳end", "abc🌷end"),
    ("abcé", "abzé"),
    ("abc\n1234\nend", "abc\n\nend"),
    ("abcd", "abcd"),
    ("", "1234"),
    ("abcd", ""),
    ("\0a\r\nx", "\0b\r\nx"),
    ("xé", "yê"),
    ("xあ", "yぁ"),
    ("x\u{10000}", "y\u{50000}"),
];
