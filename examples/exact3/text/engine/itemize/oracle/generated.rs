// Compiled in disposable copies of both crates after the untouched suites.
use crate::{bidi::Paragraph, itemize::*, items::Items, shaping::*, whitespace::phase_one};
use exact_layout::{
    BidiLevel, FontId, FontMetrics, FontStyle, Glyph, Lang, LayoutUnit, Segmentation, ShapeRequest,
    ShapedRun, Shaper, ShaperCapabilities, TextStyle,
};
use std::io::{BufReader, BufWriter, Read, Write};
use std::ops::Range;

struct Source {
    limit: usize,
    fault: usize,
    calls: Vec<(usize, usize, usize)>,
}

impl Shaper for Source {
    fn shape(&mut self, r: &ShapeRequest<'_>) -> ShapedRun {
        self.calls.push((1, r.target.start, r.target.end));
        let mut glyphs: Vec<_> = r
            .paragraph
            .char_indices()
            .filter(|(i, _)| r.target.contains(i))
            .map(|(i, ch)| Glyph {
                id: ch as u32,
                cluster: i.try_into().unwrap(),
                advance: 2.,
                x_offset: -0.,
                y_offset: 1.,
            })
            .collect();
        if r.level.0 & 1 != 0 {
            glyphs.reverse();
        }
        if let Some(g) = glyphs.first_mut() {
            match self.fault {
                1 => g.cluster = u32::MAX,
                2 => g.advance = f32::NAN,
                3 => g.x_offset = f32::INFINITY,
                4 => glyphs.reverse(),
                _ => {}
            }
        }
        let font = if self.fault == 5 {
            FontId(7).at_size(14.)
        } else {
            r.font
        };
        ShapedRun {
            font,
            glyphs: glyphs.into(),
            unsafe_to_break: None,
            unsafe_to_concat: None,
        }
    }
    fn fallback_window_limit(&self) -> usize {
        self.limit
    }
    fn fallback_window(
        &mut self,
        _: &str,
        r: Range<usize>,
        _: &FontStyle,
        _: Lang,
    ) -> Vec<(Range<usize>, FontId)> {
        self.calls.push((0, r.start, r.end));
        let spans = match self.fault {
            101 => vec![],
            102 => vec![0..0],
            103 => vec![0..1, 1..r.len()],
            104 => vec![0..2, 2..r.len()],
            105 => vec![0..usize::MAX],
            106 => vec![0..1, 1..usize::MAX],
            107 => vec![1..r.len()],
            108 => vec![0..r.len() + 1],
            109 => vec![0..r.len() - 1],
            _ => vec![0..r.len()],
        };
        spans
            .into_iter()
            .map(|s| (s, FontId((r.start % 3) as u32)))
            .collect()
    }
    fn fallback(&mut self, _: &str, _: &FontStyle, _: Lang) -> Vec<(Range<usize>, FontId)> {
        unreachable!()
    }
    fn metrics(&mut self, _: FontId) -> FontMetrics {
        unreachable!()
    }
    fn word_boundaries(&mut self, _: &str, _: Lang) -> Option<Segmentation> {
        None
    }
    fn capabilities(&self) -> ShaperCapabilities {
        ShaperCapabilities {
            range_in_context: true,
            unsafe_to_break: true,
            unsafe_to_concat: true,
        }
    }
}

fn paragraph() -> Paragraph {
    Paragraph {
        base: 0,
        levels: vec![],
        original: vec![],
        classes: vec![],
        checkpoints: vec![],
    }
}

fn decorated(text: &str, out_of_flow: bool) -> Items {
    use crate::items::ItemKind::*;
    use exact_layout::{Direction, NodeKey, VerticalAlign};
    let mut items = Items::default();
    let node = NodeKey {
        index: 3,
        generation: 1,
    };
    let z = LayoutUnit::from_raw(0);
    items.push(
        InlineBoxStart {
            node,
            direction: Direction::Ltr,
            continuation: false,
            padding_start: z,
            border_start: z,
            margin_start: z,
            vertical_align: VerticalAlign::Baseline,
            paint_only: false,
        },
        0..0,
        0,
    );
    items.push_text(text, 0, 0);
    let at = text.len();
    items.push(
        AtomicInline {
            node,
            width: z,
            height: z,
            baseline: z,
            vertical_align: VerticalAlign::Baseline,
            out_of_flow,
        },
        at..at,
        0,
    );
    items.push(
        InlineBoxEnd {
            node,
            padding_end: z,
            border_end: z,
            margin_end: z,
        },
        at..at,
        0,
    );
    items
}

fn panics() -> Vec<String> {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut messages = vec![];
    for fault in 101..=109 {
        let msg = std::panic::catch_unwind(|| {
            let styles = [TextStyle::default()];
            let flow = phase_one(&Items::plain("e\u{301}x"), &styles);
            itemize(
                &flow,
                &styles,
                &paragraph(),
                &mut Source {
                    limit: 4096,
                    fault,
                    calls: vec![],
                },
            )
        })
        .unwrap_err();
        if msg.downcast_ref::<&str>() == Some(&"omitted") {
            std::panic::resume_unwind(msg)
        }
        let s = msg
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| msg.downcast_ref::<&str>().copied())
            .unwrap();
        messages.push(s.to_owned());
    }
    std::panic::set_hook(old);
    messages
}

pub fn compare(path: &str, record: bool, n: usize) {
    let mut output = record.then(|| BufWriter::new(std::fs::File::create(path).unwrap()));
    let mut input = (!record).then(|| BufReader::new(std::fs::File::open(path).unwrap()));
    let mut seed = 0x5ca1_ab1eu32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let alphabet: Vec<_> =
        "ab()[]{ל}اa़ーあ.ᠢ\n\r\t\0\u{ad}\u{301}\u{feff}\u{202e}\u{2069}\u{200d}👩🎨"
            .chars()
            .collect();
    let styles = [TextStyle::default()];
    let style = &styles[0];
    let mut bytes = Vec::new();
    let mut want = Vec::new();
    let mut text = String::new();
    let mut src = Source {
        limit: 4096,
        fault: 0,
        calls: vec![],
    };
    for i in 0..n {
        bytes.clear();
        text.clear();
        src.calls.clear();
        if i == 0 {
            let e = block_ellipsis(style, u64::MAX);
            let edge = InlineEdge {
                margin: LayoutUnit::from_raw(-100),
                decoration: LayoutUnit::from_raw(102),
            };
            let empty = empty_run(FontId(5));
            let ok = SafeBits::Inline(1).is_safe(0);
            let heap = SafeBits::Heap(vec![u64::MAX, 1, 1 << 63].into_boxed_slice());
            for idx in [0, 63, 64, 65, 191, 192, usize::MAX] {
                write!(
                    bytes,
                    "{:?} {:?}",
                    heap.is_safe(idx),
                    SafeBits::AllSafe.is_safe(idx)
                )
                .unwrap();
            }
            write!(
                bytes,
                "{:?} {:?} {:?} {:?} {:?}",
                e.paragraph.as_str(),
                edge.advance(),
                empty,
                ok,
                panics()
            )
            .unwrap();
        }
        let count = match i {
            0 => 0,
            1 => 257,
            2 => 4097,
            _ => 1 + (next() % 11) as usize,
        };
        if i == 1 {
            text.push_str(&"(".repeat(count));
            text.push_str("aא)))");
        } else if i == 2 {
            text.push_str(&"a".repeat(count));
        } else {
            for _ in 0..count {
                text.push(alphabet[next() as usize % alphabet.len()]);
            }
        }
        let items = if i % 19 == 3 {
            decorated(&text, i % 2 == 0)
        } else {
            Items::plain(&text)
        };
        let flow = phase_one(&items, &styles);
        let levels = if i % 7 == 3 {
            crate::bidi::resolve(&flow.text, None)
        } else {
            paragraph()
        };
        src.fault = (next() % 16) as usize;
        src.limit = [0, 1, 2, 3, 4, 7, 4095, 4096, 4097, usize::MAX][i % 10];
        let result = itemize(&flow, &styles, &levels, &mut src);
        write!(
            bytes,
            "{:?} {:?}",
            result,
            result.as_ref().map(|x| x.context(i % 12))
        )
        .unwrap();
        let run = Run {
            bytes: 0..text.len(),
            level: BidiLevel((i & 1) as u8),
            script: exact_text_tables::Script::Arabic,
            font: FontId(2).at_size(12.),
            style: 0,
        };
        let edges = Edges {
            join_start: i & 2 != 0,
            join_end: i & 4 != 0,
            hyphen: i & 8 != 0,
        };
        let target = match i % 23 {
            6 => 1..text.len(),
            7 => 0..text.len() + 1,
            8 => 1..0,
            9 => 0..usize::MAX,
            10 => 0..(u32::MAX as usize + 1),
            _ => 0..text.len(),
        };
        let value = isolated(&mut src, &text, &run, style, target, edges);
        write!(
            bytes,
            "{:?} {:?} {:?}",
            value,
            hidden(text.chars().next().unwrap_or('a')),
            joining_run(&run)
        )
        .unwrap();
        let mut shaped = value.unwrap_or_else(|_| empty_run(run.font));
        let equal = runs_glyph_equal(&shaped, &shaped);
        let len = shaped.glyphs.len();
        shaped.unsafe_to_break = Some(
            (0..len)
                .map(|k| if i % 5 == 1 { k % 2 == 0 } else { i % 2 == 0 })
                .collect(),
        );
        shaped.unsafe_to_concat = Some(vec![false; len].into());
        let mut cache = CachedRun::new(run, shaped);
        let mid = if i % 17 == 0 {
            usize::MAX
        } else {
            text.len() / 2
        };
        let pos = cache.cluster_start(mid);
        let safe = cache.safe_at(mid);
        let mode = if i & 16 == 0 {
            Joining::WholeRun
        } else {
            Joining::VirtualJoiner
        };
        let end = match i % 47 {
            1 => usize::MAX,
            2 => u32::MAX as usize,
            3 => u32::MAX as usize + 1,
            _ => text.len(),
        };
        let line = cache.on_line(&mut src, &text, style, 0..end, mode, edges);
        cache.clear_safety();
        write!(
            bytes,
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            equal, pos, safe, cache.clusters, cache.safe, line, src.calls
        )
        .unwrap();
        if let Some(w) = &mut output {
            w.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes())
                .unwrap();
            w.write_all(&bytes).unwrap();
        } else {
            let r = input.as_mut().unwrap();
            let mut size = [0; 4];
            r.read_exact(&mut size).unwrap();
            want.resize(u32::from_le_bytes(size) as usize, 0);
            r.read_exact(&mut want).unwrap();
            assert!(
                want == bytes,
                "first mismatch at {i} text {text:?} limit {} fault {}\nstock {}\nlinked {}",
                src.limit,
                src.fault,
                String::from_utf8_lossy(&want),
                String::from_utf8_lossy(&bytes)
            );
        }
    }
    if let Some(w) = &mut output {
        w.flush().unwrap();
    }
    if let Some(r) = &mut input {
        assert_eq!(r.read(&mut [0]).unwrap(), 0);
    }
    println!("compared {n}");
}
