fn parse(source: &str) -> Result<Content, String> {
    let out = stock_parse(source)?;
    let mut input = pieces(source)?;
    let fields = input.fields.iter().map(String::as_str).collect::<Vec<_>>();
    let links = std::cell::RefCell::new(String::new());
    out.links_allowed(|s| {
        links.borrow_mut().push_str(&format!("{:010}{s}", s.len()));
        true
    });
    for (mode, site, answer) in [
        (0, 0, out.html(None, None)),
        (1, 17, out.html(Some(17), None)),
        (2, 17, out.rows(17)),
        (3, 0, out.data(0)),
        (4, 0, links.into_inner()),
    ] {
        input.words[0] = mode;
        input.words[1] = site;
        crate::observe::record(30, &input.words, &fields, &answer);
    }
    Ok(out)
}
#[test]
fn shapes_extra_content_vectors() {
    for s in [
        "",
        "text",
        "\n",
        "**bold**\n\n> quote",
        "> - [ ] list\n> - [x] two",
        "```\na\nb\n```",
        "[a](HTTP://example.org/i) [b](tel:1212) [c](mailto:z) [ab](/p#i)",
        "a\t\u{2028}\u{2029}-->\"\\\u{0001}&<>'",
        "## *α* ~~red~~\n\n`cmd`",
        "1. one\n2. two\n    - nested",
    ] {
        parse(s).unwrap();
    }
}

// Keep these synthetic attribute inputs below URL resolution. They exercise
// escaping of control characters and schemes at the presentation boundary.
#[test]
fn shapes_extra_attributes() {
    for href in [
        "httpx:local",
        "httpsX",
        "http",
        "a\r\nb",
        "x\u{0008}\u{000c}",
    ] {
        let mut node = Node::new("a");
        node.attrs.insert("href".into(), href.to_owned());
        node.text = Some("-->".into());
        let content = Content { nodes: vec![node] };
        crate::observe::record(30, &[2, 4, 8, 0], &["-->", href, "", ""], &content.rows(4));
    }
}
