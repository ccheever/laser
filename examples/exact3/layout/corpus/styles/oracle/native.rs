mod k {
    include!(concat!(env!("LC_LIB"), "/styles.rs"));
}
fn main() {
    let mut count = 0;
    let mut calls = 0;
    let mut prop_count = 0;
    for set in ranges::Set::BOTH {
        for seed in ranges::seeds(set) {
            let n = generate::generate(seed);
            prop_count += check_properties(&n);
            let mut t = Tree::default();
            t.push(&n, 0);
            let mut stack = vec![0; n.count()];
            for (shell, calc, html) in [
                (false, false, n.html()),
                (true, false, n.browser_html()),
                (true, true, n.browser_html_as(true)),
            ] {
                let mut dst = vec![0; html.len()];
                let got = k::lc_document_browser_html_as(
                    &t.nodes, &t.props, &t.extra, &t.text, shell, calc, &mut stack, &mut dst,
                );
                if got != Ok(html.len() as i64) || dst != html.as_bytes() {
                    let i = dst
                        .iter()
                        .zip(html.bytes())
                        .position(|(&a, b)| a != b)
                        .unwrap_or(html.len());
                    let r = i.saturating_sub(40)..(i + 60).min(html.len());
                    panic!(
                        "seed {seed} {shell} {calc} {got:?} at {i} expected {:?} got {:?}",
                        String::from_utf8_lossy(&html.as_bytes()[r.clone()]),
                        String::from_utf8_lossy(&dst[r])
                    );
                }
                calls += 1;
            }
            count += 1;
        }
    }
    println!(
        "{}",
        serde_json::json!({"documents":count,"renders":calls,"properties":prop_count})
    );
}

fn check_properties(n: &document::Node) -> usize {
    let mut count = 0;
    let mut rows = vec![0; n.properties.len() * 6];
    let mut used = 0;
    let mut probe = document::Node::default();
    for p in n.properties.iter().rev().chain(n.properties.iter()) {
        let mut x = vec![];
        let row = pack(p, &mut x);
        let mut decl = vec![0; 512 + x.len() * 32];
        let end = usize::try_from(k::lc_property_declaration(&row, &x, false, &mut decl).unwrap())
            .unwrap();
        let (name, value) = p.declaration();
        assert_eq!(&decl[..end], format!("{name}:{value}").as_bytes(), "{p:?}");
        let flags = p.accepted_by_pinned_browser() as u32
            + 2 * p.requires_layout_context() as u32
            + 4 * p.has_engine_projection() as u32
            + 8 * p.percentage().is_some() as u32
            + 16 * p.inexact_percent() as u32;
        assert_eq!(k::lc_property_flags(&row, &x).unwrap(), flags, "{p:?}");
        let mut alt = [0; 24];
        let mut track = [0; 5];
        let length =
            usize::try_from(k::lc_property_simpler(&row, &x, &mut alt, &mut track).unwrap())
                .unwrap();
        let expected = p.simpler();
        assert_eq!(length, expected.len(), "{p:?}");
        for (j, q) in expected.iter().enumerate() {
            let mut aux = vec![];
            assert_eq!(pack(q, &mut aux), alt[6 * j..6 * j + 6], "{p:?}");
            assert_eq!(aux, &track[..aux.len()]);
        }
        used = u32::try_from(k::lc_document_set(&mut rows, used, &row).unwrap()).unwrap();
        probe.set(p.clone());
        assert_eq!(used as usize, probe.properties.len());
        for (a, b) in probe.properties.iter().zip(rows.chunks_exact(6)) {
            assert_eq!(pack(a, &mut vec![]), b);
        }
        count += 1;
    }
    count + n.children.iter().map(check_properties).sum::<usize>()
}
