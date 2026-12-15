let mut samples: Vec<String>=["א","a\u{202e}1x\u{202c}א","א\u{202d}א\u{202c}z","x\u{2068}ا\u{2069}a","א\u{2066}a\u{202b}b\u{2069}a","א\u{2067}\u{202c}a\u{2069}x","א\u{202a}1\nx\u{202c}","א\u{2069}\u{202c}a","א[a(b]c)z","א\u{2329}x〉z"].iter().map(|x|x.to_string()).collect();
for n in [62,63,64,126] {
    samples.push(format!("א{}b{}z","(".repeat(n),")".repeat(n)));
    samples.push(format!("א{}b{}z","\u{202b}".repeat(n),"\u{202c}".repeat(n)));
    samples.push(format!("א{}b{}z","\u{2067}".repeat(n),"\u{2069}".repeat(n)));
}
for text in samples {
    for base in [0,1] {
        let _=resolve(&text,Some(base));
        TE_EMBED.with(|v|{let row=v.take();assert_eq!(row.len(),1+text.chars().count()*3);emit(&row)});
    }
}
