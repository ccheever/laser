#[test]
fn check_scan_capacity() {
    // Diagnostic headroom must not exclude a representable input.
    let max = u32::MAX as usize;
    assert_eq!(scan_capacity(max - 193).unwrap(), max - 1);
    assert_eq!(scan_capacity(max - 192).unwrap(), max);
    assert_eq!(scan_capacity(max - 191).unwrap(), max);
    assert_eq!(scan_capacity(max).unwrap(), max);
    assert_eq!(scan_capacity(max + 1).unwrap_err().line, 1);
    assert_eq!(
        scan_capacity(max + 1).unwrap_err().message,
        "SVG input exceeds the u32 buffer range"
    );
    assert_eq!(next_capacity(max / 2).unwrap(), max - 1);
    assert_eq!(next_capacity(max / 2 + 1).unwrap(), max);
    assert!(next_capacity(max).is_err());
}

#[test]
fn page_boundaries() {
    // Reuse the same K scanner on small loans so every byte of the
    // opening and closing delimiters crosses a loan boundary in turn.
    let payload = "ab ".repeat(128);
    let docs=[
        format!("<svg><text><!-->{payload}</text></svg>"),
        format!("<svg><text><!--->{payload}</text></svg>"),
        format!("<svg><text><?>{payload}</text></svg>"),
        format!("<svg></bad{}name>", " ".repeat(128)),
        format!("<?one {payload}?><!-- {payload} --><svg><text>&amp;{payload}é<![CDATA[a&b{payload}]]></text></svg>"),
        format!("<!DOCTYPE svg [ ]><svg width='19'><g/><text>{payload}&#x1f642;{payload}</text></svg>"),
        format!("<svg><style>/*{payload}*/rect{{fill:red}}</style><rect/><text>{payload}</text></svg>"),
        format!("<svg><!--{payload}\n{payload}--><text>\n{payload}</g></svg>"),
        format!("<svg><text>{payload}&bad;{payload}</text></svg>"),
        format!("<svg><text>{payload}</text><text>a{payload}</text></svg>"),
        format!("<svg><text x='>'>{payload}&#0;{payload}</text></svg>"),
    ];
    for text in docs {
        let expected = format!("{:?}", parse(&text));
        for n in 16..=128 {
            let pages = Pages::with_page(text.as_bytes(), false, n).unwrap();
            assert_eq!(
                format!("{:?}", lower::lower_pages(pages)),
                expected,
                "page {n}: {text}"
            );
        }
    }
}
