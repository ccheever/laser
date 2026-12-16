fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as usize
}

fn main() {
    let mut seed = 1184;
    let pieces = [
        "",
        "a b",
        "0",
        "\t",
        "\r\n",
        "//",
        "€",
        "\u{3000}",
        "a",
        "\\",
        "'",
        "\"",
        "`",
        "/ a b /",
        "$",
        "!",
        "&&",
        "=",
        "(",
        "é",
        "\0",
        "ß",
        "🚀",
        ":",
        "//\nx",
        "<script",
        "</TEMPLATE",
        "<Scripture",
        "x\u{2029}",
    ];
    let ids = ["", "a_1", "-", "a!", "é", "feed", "A", "slot-12"];
    let tags = [
        "remote-surface",
        "widget-surface",
        "",
        "REMOTE-SURFACE",
        "a",
        "widget-surface\n",
    ];
    let attrs = [
        "",
        "\x0cstyle='a:b'\x0cclass='z'", "\x0bstyle='a:b'",
        " style",
        " style='x'",
        " style=\"&#xD800;&amp;\"",
        " STYLE = 'a&gt;b'",
        " class='foo'",
        " x=1",
        " disabled",
        " =",
        " data-x='>'",
        " style=unquoted",
        " class=x",
        " style='&#x00080;'",
        " style='&lt;/style>'",
        " style='&#x+10FFFF;'",
        " style='&#1114112;'",
        "\t",
        " style='A&#39;B'",
        " style='é'",
        " style='",
        " style='&amp;&amp; &x;&;'",
        " style=' &lt;!--'",
    ];
    let css = [
        "",
        "if(node.getAttribute(name)!==String(value))node.setAttribute(name,value);",
        "if(fresh||node.getAttribute(name)!==String(value))node.setAttribute(name,value);",
        "node.setAttribute(name,value);",
    ];
    let mut dst = [0; 4096];
    let mut a = [0; 1024];
    let mut b = [0; 1024];
    let mut c = [0; 1024];
    let mut rows = [0; 256];
    let mut seen = 0u64;
    let mut composite_seed = seed;
    let mut files = BTreeMap::new();
    let (mut documents, mut batches) = (0, 0);
    for i in 0..1_000_000 {
        let mut src = String::new();
        for _ in 0..next(&mut seed) % 15 {
            src.push_str(pieces[next(&mut seed) % pieces.len()]);
        }
        if i % 8 == 0 {
            src.push((i as u8) as char);
        }
        assert_eq!(adapted::emit_windows(&src, 4 + i % 13), sdui::emit_module_js(&src).as_bytes(),
                   "module windows {i} {src:?}");
        assert_eq!(adapted::brotli_size(&src), sdui::brotli_size(&src), "brotli {i} {src:?}");
        let id = ids[next(&mut seed) % ids.len()];
        assert_eq!(adapted::stream::template_windows(id, &src, 1 + i % 9),
                   sdui::stream::emit_deferred_slot_template(id, &src), "template pieces {i} {src:?}");
        let mut bytes = src.as_bytes().to_vec();
        if i % 23 == 0 {
            bytes.push(128 + (i % 128) as u8);
        }
        let data = bytes.repeat(1 + i % 7);
        assert_eq!(adapted::stream::hash_windows(&data, 64),
                   sdui::stream::sha256_b64(&data), "hash pieces {i} {data:?}");
        let module = surfaces::web_emit_module_js(&bytes, &mut dst).unwrap();
        if let Ok(s) = std::str::from_utf8(&bytes) {
            let answer = sdui::emit_module_js(s);
            assert_eq!(module, answer.len() as i64, "module {i} {s:?}");
            assert_eq!(
                &dst[..module as usize],
                answer.as_bytes(),
                "module {i} {s:?}"
            );
        } else {
            assert_eq!(module, -2, "{i} {bytes:?}");
        }
        let n = surfaces::web_emit_deferred_slot_template(id.as_bytes(), &bytes, &mut dst).unwrap();
        if let Ok(s) = std::str::from_utf8(&bytes) {
            match sdui::stream::emit_deferred_slot_template(id, s) {
                Ok(expected) => {
                    assert_eq!(n, expected.len() as i64, "{i} {id} {s:?}");
                    assert_eq!(&dst[..n as usize], expected.as_bytes(), "{i} {s:?}");
                }
                Err(e) => {
                    let m = surfaces::web_surfaces_error(n, &mut dst).unwrap();
                    assert_eq!(&dst[..m as usize], e.as_bytes(), "{i} {id} {s:?}");
                }
            }
        } else {
            assert_eq!(n, -2, "{i} {bytes:?}");
        }
        let js = format!(
            "{}{}{}",
            src,
            css[next(&mut seed) % css.len()],
            css[next(&mut seed) % css.len()]
        );
        let expected = reference::rewrite_dynamic_styles_to_cssom(&js);
        assert_eq!(adapted::publish::css_windows(&js, 13 + i % 91), expected, "CSS windows {i} {js:?}");
        if i % 17 == 0 {
            assert_eq!(adapted::publish::css_windows(&expected, 103), expected, "repeat CSS windows {i}");
        }
        let n = surfaces::web_rewrite_dynamic_styles_to_cssom(js.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "css {i} {js:?}");
        let mut html = String::from("<head></head>");
        for _ in 0..next(&mut seed) % 4 {
            html.push_str(["<p", "<i", "<script", "<style", "<!x", "</b"][next(&mut seed) % 6]);
            for _ in 0..next(&mut seed) % 6 {
                html.push_str(attrs[next(&mut seed) % attrs.len()]);
            }
            html.push_str([">", "/>", "></script>", "></style>", ""][next(&mut seed) % 5]);
        }
        let expected = reference::hoist(&html);
        let n = surfaces::web_surfaces_hoist(
            html.as_bytes(),
            &mut a,
            &mut b,
            &mut rows,
            &mut c,
            &mut dst,
        )
        .unwrap();
        assert_eq!(
            &dst[..n as usize],
            expected.as_bytes(),
            "hoist {i} {html:?}"
        );
        let tag = tags[next(&mut seed) % tags.len()];
        let pair = (
            ["Accept", "ACCept", "Other", "Accept "][next(&mut seed) % 4],
            [
                "application/vnd.exact.x3rs+bin",
                "application/vnd.exact.x3rs+Bin",
                "",
            ][next(&mut seed) % 3],
        );
        let facts = plan::Plan {
            fetches: vec![plan::Fetch { headers: 0 }],
            pairs: &[pair],
            nodes: &[tag],
        };
        let mut expected = vec![];
        push_surface_attr(&facts, 0, &mut expected);
        let n = surfaces::web_push_surface_attr(tag.as_bytes(), &mut dst).unwrap();
        assert_eq!(
            &dst[..n as usize],
            expected.concat().as_bytes(),
            "attr {i} {tag}"
        );
        let mut store = vec![];
        for (index, s) in [pair.0, pair.1, tag].iter().enumerate() {
            rows[index * 2] = store.len() as u32;
            rows[index * 2 + 1] = s.len() as u32;
            store.extend_from_slice(s.as_bytes());
        }
        assert_eq!(
            surfaces::web_plan_uses_sdui(&store, &rows[..6], 1).unwrap(),
            i64::from(plan_uses_sdui(&facts)),
            "plan {i} {pair:?} {tag}"
        );
        assert_eq!(adapted::publish::plan_uses_sdui(&facts), plan_uses_sdui(&facts));
        let mut attrs = vec![];
        adapted::publish::push_surface_attr(&facts, 0, &mut attrs);
        assert_eq!(attrs, expected);
        compare_head(seen, &mut composite_seed, &src, &bytes);
        add_document(seen, &mut composite_seed, &html, &src, &mut files);
        if files.len() == 1000 {
            documents += compare_batch(seen, &mut files, &js);
            batches += 1;
        }
        seen += 1;
    }
    println!("{seen} {documents} {batches}");
}
