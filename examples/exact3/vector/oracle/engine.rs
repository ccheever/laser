// Original test helpers and engine. The candidate gets a traversal tape
// with mask bits and resolved alternatives, never the selected channel.
mod reference {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/support/oracle.rs"
    ));
    fn color(bytes: &mut Vec<u8>, text: Option<String>) {
        if let Some(s) = text {
            bytes.push(s.len().try_into().unwrap());
            bytes.extend(s.bytes());
        } else {
            bytes.push(0)
        }
    }
    pub fn capture(source: &str) {
        let snap = boot_snapshot(contract::compile(source).unwrap());
        let mut data = vec![];
        fn visit(snap: &DevStyleSnapshot, id: SsrViewId, data: &mut Vec<u8>) {
            let Some(node) = snap.view_node(id) else {
                return;
            };
            let env = exact_kernel_style::Env::default();
            let vp = SvgViewport {
                width: 24.,
                height: 24.,
                env: &env,
            };
            if node.node_type == NodeType::Svg {
                data.push(1);
            } else if svg::geometry(node.node_type, node.props, node.style, vp).is_some() {
                data.push(2);
                data.extend(snap.view_site(id).unwrap().0.to_le_bytes());
                let s = node.style;
                data.push(s.mask.has(StyleId::Fill) as u8);
                data.push(s.mask.has(StyleId::Stroke) as u8);
                color(data, resolve_paint(&s.fill, s));
                color(data, resolve_paint(&s.stroke, s));
                color(data, resolve_paint(&Paint::CurrentColor, s));
            } else {
                data.push(3);
            }
            for child in node.children() {
                visit(snap, child, data)
            }
            data.push(0);
        }
        for root in snap.roots() {
            visit(&snap, root, &mut data)
        }
        let mut answer = vec![];
        for group in paint_sites(source) {
            answer.push(1);
            for (site, channel, paint) in group {
                answer.push(2);
                answer.extend(site.to_le_bytes());
                answer.push(channel);
                color(&mut answer, Some(paint));
            }
            answer.push(0);
        }
        super::emit("snapshot", &data, &answer);
    }
}
fn engine_samples() {
    for count in [1, 2, 4, 8] {
        let mut app = String::from("component App\n  view\n    column\n");
        for i in 0..count {
            let color = ["red", "blue", "green"][i % 3];
            app+=&format!("      svg width=24 height=24 color=\"{color}\"\n        g\n          circle r=2\n          rect width=4 height=5 fill=\"none\" stroke=\"currentColor\"\n          path d=\"M1 0L2 1\" fill=\"{color}\"\n");
        }
        reference::capture(&app);
    }
}
