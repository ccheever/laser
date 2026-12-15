use exact_kernel_style::{NodeType, StyleProps};
use exact_svg_file::{natural, sniff, Document, Error, Natural, SvgOp, DEFAULT_SIZE, MAX_DEPTH};
use std::io::Write;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn parse(s: &str) -> Result<Document, Error> {
    let doc = exact_svg_file::parse(s);
    let mut dst = std::io::BufWriter::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::var("SVG_DUMP").unwrap())
            .unwrap(),
    );
    writeln!(
        dst,
        "{:?} {} {:?} {:?}",
        doc.as_ref().err().map(ToString::to_string),
        s.len(),
        doc,
        doc.as_ref().map(Document::islands)
    )
    .unwrap();
    if let Ok(d) = &doc {
        if s.len() < 900 {
            let mut words = vec![d.root, d.svg, d.text as u32];
            for op in &d.ops {
                match op {
                    SvgOp::CreateView { id, node_type } => {
                        words.extend([1, *id, *node_type as u32])
                    }
                    SvgOp::SetChildren { id, children } => {
                        words.extend([3, *id, u32::try_from(children.len()).unwrap()]);
                        words.extend(children);
                    }
                    SvgOp::AttachRoot { id } => words.extend([5, *id]),
                    _ => {}
                }
            }
            println!(
                "TREE {}:{}",
                hex(s.as_bytes()),
                hex(&words
                    .into_iter()
                    .flat_map(u32::to_le_bytes)
                    .collect::<Vec<_>>())
            );
        }
    }
    doc
}

#[test]
fn additional_documents() {
    for s in [
        "","<g/>","<bad:svg/>","\n<![CDATA[ ]]>","\n<x/>","<svg><x></svg>",
        "<svg><g font-family='initial'/><marker font-weight='lightER'/></svg>",
        "<svg><rect width='-0001.50%' height='-0010.50' x='-1.000e30%' y='0.00%'/></svg>",
        "<svg><style>path, #abc, .a, .c, .a.b{opacity:0.1}.other{a:b}.a.c{stroke:red}</style><path id='abc' class='c b a b c a d e f g h i j k l m n o p q'/></svg>",
        "<svg/>","<svg><svg/></svg>","<svg:svg><svg:rect/></svg:svg>",
        "<svg systemLanguage='en'><script/></svg>","<svg><text>A<![CDATA[B]]>c<tspan x='2' y='3'>hello</tspan>tail</text></svg>",
        "<svg><switch><path requiredFeatures='a'/><g systemLanguage='en'><rect/></g><circle/><path/></switch></svg>",
        "<svg><title><rect/></title><g requiredExtensions='x'><rect/></g><foo/><script/><image/><animate/><textPath/><font/><foreignObject/></svg>",
        "<svg><g font-weight='400'><text font-weight='bolder' font-size='10pt' font-family='Gill Sans, serif' font-style='oblique' x='1'>a</text><text font-weight='lighter' font-family='Gill Sans, serif'>b</text></g></svg>",
        "<svg><g font-family='default'/><text font-family='&quot;serif&quot;, serif'>hi</text><text font-family='serif sans'>test</text></svg>",
        "<svg><style>/* a */ .x{fill:red;opacity:50%}g + path {a:b}@import url(x);</style><rect class='x x' height='90%' width='4' x='2' style='fill:blue;stroke-width:3' /></svg>",
        "<svg><svg:style>.xx{a:b}</svg:style><circle class='xx' xlink:href='#foo' r='8' fill='bad' cx='50%'/></svg>",
        "<svg><filter><fePointLight x='1' y='2' z='3'/><feOffset dx='0' dy='1'/><feMorphology radius='2'/></filter></svg>",
        "<svg><marker/><symbol/><pattern/><polyline/><polygon/><line/><ellipse/><linearGradient/><radialGradient/><stop/><defs/><mask/><clipPath/></svg>",
        "<svg><rect unknown='a' href='a' id='foo' fill='丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸丸'/></svg>",
        "<svg><rect width='-1' height='-10%' stroke-width='3' opacity='12%' x='bad'/></svg>",
        "<svg><rect disabled='true' tabIndex='3' aria-label='x' scrollTop='0.5' some:foreign='x'/></svg>",
        "<svg><text x='1' y='5'>a<!-- -->b<tspan/>c<desc/>d</text></svg>",
        "<svg><g style='fill:red' fill='blue' fill='pink' id='base'/><style>#base{fill:black}</style></svg>",
        "<svg><g><style>g{opacity:0.6}</style></g></svg>",
        "<svg><style>@media { a{} } .a{color: red}</style><rect class='a'/></svg>",
        "<svg><style>a{fill:#fff}</style><![CDATA[test]]></svg>",
        "<svg><style>g{fill:red}</style><style>g{fill:blue}</style><g/></svg>",
        "<svg><use href='#abc' xlink:href='#x'/></svg>",
        "<svg><style>/*test*/ rect{fill: red !important}</style><rect/></svg>",
    ]{let _=parse(s);}
    for count in [255, 256, 257] {
        let _ = parse(&format!("<svg>{}</svg>", "<x/>".repeat(count)));
        let _ = parse(&format!(
            "<svg>{}{}</svg>",
            "<g>".repeat(count),
            "</g>".repeat(count)
        ));
    }
    for count in [49999, 50000] {
        let _ = parse(&format!("<svg>{}</svg>", "<title/>".repeat(count)));
    }
    let mut seed = 125u32;
    for _ in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let _ = parse(&format!(
            "<svg><g opacity='{}%'><rect width='{}' height='{}' fill='#{:06x}'/></g></svg>",
            seed % 100,
            seed % 200,
            seed % 75,
            seed & 0xffffff
        ));
    }
}
