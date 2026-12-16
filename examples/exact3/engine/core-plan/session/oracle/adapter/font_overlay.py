"""Lend typed root slots and font projections to the session owner."""
from pathlib import Path
import shutil


def install_font(directory, replace):
    font = directory / "root_font.rs"
    shutil.copyfile(Path(__file__).with_name("font_bridge.rs"), directory / "font_bridge.rs")
    replace(font, "    links.styles?.named.or_else", "\n}", """    let named = links.styles.and_then(|unit| unit.named);
    match super::port::native::ffi::cp_styles_readers(
        links.styles.is_some(), named.is_some(), SELECT & crate::ROOT_FONT != 0,
        crate::sets_root_font(used),
    ).unwrap() {
        0 => None,
        1 => named,
        2 => Some(exact_core::style_ir::named::BODY_READERS),
        _ => unreachable!(),
    }""")
    replace(font, "impl Size {", "    roots: Vec<SlotId>,", """pub(super) struct RootFont {
    port: super::port::Port,
""")
    replace(font, "        forward: bool,\n    ) -> Self {", "    pub(super) fn stage(",
            """        forward: bool,
        port: super::port::Port,
    ) -> Self {
        let parents = plan.nodes.iter().map(|n| n.parent.map_or(u32::MAX, |p| p.0)).collect::<Vec<_>>();
        let ids = order.iter().map(|id| id.0).collect::<Vec<_>>();
        let mut roots = vec![0; ids.len()];
        let len = super::port::native::ffi::cp_styles_font_new(&ids, &parents, &mut roots).unwrap();
        assert!(len <= roots.len() as u64);
        roots.truncate(len as usize);
        let roots = roots.into_iter().map(SlotId::initial).collect();
        let value = Self { port, roots, forward };
        value.send(203, host.points().to_bits().into(), 0);
        value
    }

""")
    adapter = Path(__file__).resolve().parents[3] / "styles/oracle/adapter/font.rs"
    body = adapter.read_text().replace("crate::styles::ffi::", "super::port::native::ffi::")
    assert body.count("self.host.points()") == 1
    replace(font, "        let mut next = None;", "\n    }",
            body.replace("self.host.points()", "self.host().points()").rstrip())
    replace(font, "        if SELECT & crate::ROOT_FONT == 0 {\n            return result;", "\n    }",
            """        if let Some((_, Some(font))) = self.parts_mut() {
            font.send(206, result.is_ok().into(), host.points().to_bits().into());
        }
        result""")
    text = font.read_text()
    assert text.count("font.size.resolve(host)") == 1
    text = text.replace("font.size.resolve(host)", "font.effective(host)")
    font.write_text(text + '\ninclude!("font_bridge.rs");\n')
