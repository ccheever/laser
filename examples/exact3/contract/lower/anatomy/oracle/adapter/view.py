from pathlib import Path
here=Path(__file__).resolve().parent

def install(a):
    a.write_text(a.read_text()+'\n'+(here/'view.rs').read_text()+(here/'label.rs').read_text())
    lib=a.parent/'anatomy/library.rs'
    text=lib.read_text()
    start=text.index('/// Texts by literal')
    end=text.index('/// What the button rules',start)
    text=text[:start]+text[end:]
    start=text.index('    let mut labels = std::collections::HashMap::new();')
    end=text.index('    let cx = Buttons',start)
    text=text[:start]+'    let labels = super::AnatomyView::new(&c.view);\n'+text[end:]
    text=text.replace("labels: Labels<'a>", "labels: super::AnatomyView<'a>")
    start=text.index('cx.labels\n')
    end=text.index('\n            }),',start)
    text=text[:start]+'cx.labels.label(id).is_none_or(|(e, bound)| cx.mentions(e, state, &bound))'+text[end:]
    lib.write_text(text)
    text=a.read_text()
    start=text.index('fn element(')
    end=text.index('/// The styles a node',start)
    a.write_text(text[:start]+(here/'elements.rs').read_text()+'\n'+text[end:])
    text=lib.read_text()
    start=text.index("fn elements<'n>")
    end=text.index('\n}',start)+2
    lib.write_text(text[:start]+"""fn elements<'n>(nodes: &'n [Node], f: &mut dyn FnMut(&'n [Attr])) {
        for node in super::anatomy_elements(nodes,None) {
            let Node::Element {attrs,..}=node else {unreachable!()};
            f(attrs);
        }
    }"""+text[end:])
    slot=a.parent/'anatomy/slot.rs'
    text=slot.read_text()
    start=text.index("fn placement<'c>")
    end=text.index('\n}',start)+2
    text=text[:start]+(here/'placement.rs').read_text()+(here/'host_input.rs').read_text()+text[end:]
    start=text.index('/// Whether a tag draws SVG')
    end=text.index('/// The chain rows an attribute',start)
    text=text[:start]+text[end:]
    text=text.replace('fn deny_rows(tag: &str, svg:', 'fn deny_rows(svg:')
    text=text.replace('svg || is_svg(tag)', 'svg').replace('deny_rows(tag, svg, a)', 'deny_rows(svg, a)')
    start=text.index('    let mut in_svg = false;')
    end=text.index('                let mut rows = Vec::new();',start)
    text=text[:start]+"""    Some(
        chain
            .into_iter()
            .filter_map(|(node, svg)| {
                let Node::Element { tag, attrs, .. } = node else {
                    return None;
                };
"""+text[end:]
    slot.write_text(text)
    platform=a.parent/'anatomy/platform.rs'
    text=platform.read_text()
    start=text.index('/// Whether inject ')
    end=text.index('/// A `fn`:',start)
    text=text[:start]+(here/'provider.rs').read_text()+'\n'+text[end:]
    text=text.replace('components: &[(&Component, &str)]','components: &[(&Component, u32)]')
    text=text.replace('    let helds: Vec<Held> = loop {',"""    let mut graph = None;
    let helds: Vec<Held> = loop {""")
    text=text.replace('        let mut next = Vec::new();',"""        let mut next = Vec::new();
        let mut registers = None;""",1)
    call='if provided(&scan, components, &helds, i, &p.name, &mut Vec::new()) {'
    assert text.count(call)==1
    text=text.replace(call,"""let graph = graph.get_or_insert_with(|| AnatomyProviders::project(components));
                let values = registers.get_or_insert_with(|| graph.operands.iter()
                    .map(|&(writer, expr)| u8::from(scan.viewport(expr, &helds[writer].0)))
                    .collect::<Vec<_>>());
                if graph.provided(i, &p.name, values) {""")
    platform.write_text(text)
