use exact_kernel_style::{clip::ClipPath, style::link_effects, svg::filter::FilterList};
fn measure(kind: usize, s: &str) -> Option<(usize, usize)> {
    if kind == 0 {
        let f = FilterList::parse(s)?;
        Some((0, f.0.len()))
    } else {
        let clip = ClipPath::parse(s)?;
        if let Some(url) = clip.url() {
            return Some((1, url.len()));
        }
        if !clip.commands().is_empty() {
            return Some((2, clip.commands().len()));
        }
        Some((if clip == ClipPath::default() { 0 } else { 3 }, 0))
    }
}
fn main() {
    let layers = [
        [
            "none",
            "blur(4px)",
            "saturate(2) brightness(0.5)",
            "drop-shadow(1px 2px 3px red)",
            "url(#outline)",
            "Hue-Rotate(3rad)",
            "grayscale(40%)",
            "blur(-5px)",
            "garbage",
            "url(http://example.com)",
            "blur(1px) invert(20%)",
            "contrast()",
        ],
        [
            "none",
            "url(#header)",
            "url('#a')",
            "path('M0 0L10 10Z')",
            "path(evenodd, 'M2 2h5z')",
            "inset(1px 2px)",
            "circle(4px)",
            "polygon(0 0,100% 0,0 100%)",
            "path('broken')",
            "url(a)",
            "none junk",
            "",
        ],
    ];
    let mut before = Vec::new();
    for (kind, group) in layers.iter().enumerate() {
        for css in group {
            before.push(measure(kind, css));
        }
    }
    link_effects();
    for (kind, group) in layers.iter().enumerate() {
        for (j, css) in group.iter().enumerate() {
            let entry = measure(kind, css);
            assert_eq!(entry, before[12 * kind + j]);
            let (tag, n) = entry.unwrap_or((255, 0));
            print!("{kind:02x}{tag:02x}{n:02x}");
            for b in css.bytes() {
                print!("{b:02x}")
            }
            println!();
        }
    }
}
