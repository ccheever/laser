//! Full caller comparison. Built against stock and the adapter separately.
#[cfg(meter)]
mod memory;
mod inline_bench;
use exact_layout::*;
use exact_text::{
    items::Items,
    lines::{Prepared, Settings},
};
use std::hint::black_box;
use std::io::Write;

fn main() {
    let mut direction = Direction::Ltr;
    let mut inputs = vec![];
    let corpus = include_str!(concat!(env!("RUST_TREE"), "/text/engine/tests/breaks.txt"));
    for line in corpus.lines() {
        if let Some(header) = line.strip_prefix("@ ") {
            direction = if header.split(' ').nth(2) == Some("rtl") {
                Direction::Rtl
            } else {
                Direction::Ltr
            };
        } else if !(line.is_empty() || line.starts_with(['#', '='])) {
            inputs.push((Items::plain(line), direction));
        }
    }
    assert_eq!(inputs.len(), 271);
    let styles = [TextStyle {
        font: FontStyle {
            size: 17.,
            ..Default::default()
        },
        ..Default::default()
    }];
    let decorated: Vec<_> = inputs.iter().map(|(items,_)|
        format!(" {}\r\n\u{200e}  x ", items.text())).collect();
    let execute = |mut out: Option<&mut std::io::BufWriter<std::fs::File>>| {
        let mut shaper = DeterministicShaper::default();
        let mut count = 0;
        for (items, direction) in &inputs {
            let settings = Settings {
                width: LayoutUnit::from_f64(320., Rounding::Trunc).unwrap(),
                direction: *direction,
                ..Default::default()
            };
            let mut p = Prepared::new(black_box(items), &styles, settings, &mut shaper).unwrap();
            let lines = p.layout(&mut shaper, None);
            if let Some(file) = &mut out {
                writeln!(file, "{lines:?}").unwrap();
            }
            count += black_box(lines).len();
        }
        count
    };
    let settings=|direction|Settings {width:LayoutUnit::from_f64(320.,Rounding::Trunc).unwrap(),direction,..Default::default()};
    let make=|items:&Items,direction|Prepared::new(items,&styles,settings(direction),&mut DeterministicShaper::default()).unwrap();
    let prepared:Vec<_>=inputs.iter().map(|(items,direction)|make(items,*direction)).collect();
    let edges = inline_bench::edges();
    let text_edges = boxed_text();
    let lay_out_boxes = || make(black_box(&text_edges),Direction::Ltr)
        .layout(&mut DeterministicShaper::default(), None);
    let mut placed = Items::plain("x");
    for index in 0..512usize {
        let pos = 1 + 2 * index;
        placed.push_text(" ", pos, 0);
        placed.push(exact_text::items::ItemKind::AtomicInline {
            node: NodeKey { index: index as u32, generation: 0 },
            width: LayoutUnit::ZERO, height: LayoutUnit::ZERO, baseline: LayoutUnit::ZERO,
            vertical_align: VerticalAlign::Baseline, out_of_flow: true,
        }, pos+1..pos+2, 0);
    }
    let end_walk = make(&placed, Direction::Ltr);
    let offer=exact_text::lines::LineOffer::width(prepared[0].settings.width);
    if let Some(path) = std::env::args().nth(1) {
        let mut flow = std::io::BufWriter::new(std::fs::File::create(format!("{path}.flow")).unwrap());
        for ((items, _), dirty) in inputs.iter().zip(&decorated) {
            writeln!(flow, "{:?}", exact_text::whitespace::phase_one(items, &styles)).unwrap();
            writeln!(flow, "{:?}", exact_text::whitespace::collapse_normal(dirty)).unwrap();
            writeln!(flow, "{:?}", Items::plain(dirty).items()).unwrap();
        }
        flow.flush().unwrap();
        let edge_lines = lay_out_boxes();
        assert!(edge_lines.len() > 1);
        std::fs::write(format!("{path}.boxes"), format!("{:?}", edge_lines)).unwrap();
        let nested = nested_boxes(&edges);
        assert_eq!(nested.items().len(), edges.len()+64);
        std::fs::write(format!("{path}.nested"), format!("{:?}", nested.items())).unwrap();
        let mut detail=std::io::BufWriter::new(std::fs::File::create(format!("{path}.detail")).unwrap());
        let mut sh=DeterministicShaper::default();
        for p in &prepared {
            let b=exact_text::bidi::resolve(&p.flow.text,Some(p.bidi.base));
            let items=exact_text::itemize::itemize(&p.flow,&styles,&p.bidi,&mut sh).unwrap();
            let min=p.min_content_width(&mut sh);
            let metrics=p.measure_block(offer,Some(&mut sh));
            writeln!(detail,"{:?}",(b,items,&p.breaks,p.estimated_bytes(),min,metrics)).unwrap();
        }
        writeln!(detail,"{:?}",end_walk.layout(&mut sh,None)).unwrap();
        let edits=edit_trace();
        writeln!(detail,"{:?}",(edits.text(),edits.epoch(),edits.lines())).unwrap();
        detail.flush().unwrap();
        let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        println!("{}", execute(Some(&mut file)));
        file.flush().unwrap();
        return;
    }
    let count = execute(None);
    #[cfg(meter)]
    let result = memory::peak(|| assert_eq!(execute(None), count));
    #[cfg(not(meter))]
    let result = {
        let start = std::time::Instant::now();
        assert_eq!(execute(None), count);
        start.elapsed().as_nanos()
    };
    println!(
        "{result} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        cancellation(2048, 0),
        cancellation(8192, 33),
        cancellation(65536, 257),
        section(|| for (item, _) in &inputs {
            black_box(exact_text::whitespace::phase_one(black_box(item), black_box(&styles)));
        }),
        section(|| for input in &decorated {
            black_box(exact_text::whitespace::collapse_normal(black_box(input)));
        }),
        section(|| for input in &decorated {
            black_box(Items::plain(black_box(input)));
        }),
        section(|| for p in &prepared {
            black_box(exact_text::bidi::resolve(black_box(&p.flow.text),Some(p.bidi.base)));
        }),
        section(|| for p in &prepared {
            black_box(exact_text::itemize::itemize(black_box(&p.flow),&styles,&p.bidi,&mut DeterministicShaper::default()).unwrap());
        }),
        section(|| for (items,direction) in &inputs {
            black_box(make(black_box(items),*direction));
        }),
        section(|| for p in &prepared {
            black_box(black_box(p).layout(&mut DeterministicShaper::default(),None));
        }),
        section(|| for p in &prepared {
            black_box(black_box(p).min_content_width(&mut DeterministicShaper::default()));
        }),
        section(|| for p in &prepared {
            black_box(black_box(p).measure_block(offer,Some(&mut DeterministicShaper::default())));
        }),
        section(|| { black_box(edit_trace()); }),
        section(|| { black_box(black_box(&end_walk).layout(&mut DeterministicShaper::default(),None)); }),
        section(|| { black_box(nested_boxes(black_box(&edges))); }),
        section(|| { black_box(lay_out_boxes()); })
    );
    #[cfg(owner_meter)]
    memory::require_owners(0b1111100); // paragraph, store, direction, CSS and glyphs
}

// Include item collection, preparation creation, cancellation before the
// first poll and the last empty iterator probe. Keep the input outside.
fn cancellation(marks: usize, expected: usize) -> usize {
    let text = "\u{200e}".repeat(marks);
    let task = || {
        let arena = FragmentArena::default();
        let job = exact_text::lines::Preparation::new(
            Items::plain(black_box(&text)),
            std::rc::Rc::new(vec![TextStyle::default()]),
            Settings::default(),
            DeterministicShaper::default(),
            None,
            &CalcTable::default(),
            None,
            arena.clone(),
        )
        .unwrap();
        drop(black_box(job));
        let mut q = arena.release_queue();
        let mut used = 0;
        while q.drain(1) == 1 {
            used += 1;
        }
        assert!(q.is_empty());
        assert_eq!(used, expected);
    };
    task();
    #[cfg(meter)]
    {
        memory::peak(task)
    }
    #[cfg(not(meter))]
    {
        let start = std::time::Instant::now();
        for _ in 0..8 {
            task();
        }
        start.elapsed().as_nanos() as usize
    }
}

fn section(task: impl Fn()) -> usize {
    task();
    #[cfg(meter)]
    { memory::peak(task) }
    #[cfg(not(meter))]
    {
        let start = std::time::Instant::now();
        for _ in 0..4 { task(); }
        start.elapsed().as_nanos() as usize
    }
}

// Build the same styled source, then edit both ends and the middle.
// All source offsets are valid UTF-8 boundaries on this ASCII fixture.
fn edit_trace() -> exact_text::edit::ParagraphState {
    use exact_text::edit::{EditReceipt,ParagraphState};
    let text="green blue red blue ".repeat(8);
    let mut items=Items::default();
    for (i,part) in text.as_bytes().chunks(10).enumerate(){
        items.push_text(std::str::from_utf8(part).unwrap(),i*10,i%2);
    }
    let mut shaper=DeterministicShaper {em: 10.};
    let styles=vec![TextStyle::default();2];
    let settings=Settings{width:LayoutUnit::from_raw(8192),..Settings::default()};
    let mut state=ParagraphState::with_items(text,&items,styles,settings,Epoch(0),&mut shaper,None).unwrap();
    for i in 1..=32 {
        let len=state.text().len();
        let (range,s)=match i%4 {
            0=>(0..1,"G"),1=>(len..len,"red "),2=>(len/2..len/2+2,"ix"),_=>(len-4..len,"")
        };
        let change=EditReceipt{range,new_text:s.into(),epoch:Epoch(i)};
        black_box(state.apply(change,&mut shaper,None).unwrap());
    }
    state
}

fn nested_boxes(edges: &[(bool, u32, u32, bool)]) -> Items {
    use exact_text::items::ItemKind;
    let mut items = Items::default();
    let z = LayoutUnit::ZERO;
    for (i, &(open, index, generation, paint_only)) in edges.iter().enumerate() {
        let node = NodeKey { index, generation };
        let kind = if open {
            ItemKind::InlineBoxStart {
                node, direction: Direction::Ltr, continuation: false,
                padding_start: z, border_start: z, margin_start: z,
                vertical_align: Default::default(), paint_only,
            }
        } else {
            ItemKind::InlineBoxEnd {
                node, padding_end: z, border_end: z, margin_end: z,
            }
        };
        items.push(kind, i..i+1, 0);
    }
    items
}

fn boxed_text() -> Items {
    use exact_text::items::ItemKind;
    let mut input = Items::default();
    let z = LayoutUnit::ZERO;
    for i in 0..128usize {
        let node = NodeKey {index:i as u32, generation:1};
        let offset = i*5;
        input.push(ItemKind::InlineBoxStart {
            node, direction:Direction::Ltr, continuation:false, padding_start:z,
            border_start:z, margin_start:z, vertical_align:Default::default(), paint_only:i%3==0,
        }, offset..offset, 0);
        input.push_text("a bc ", offset, 0);
        let end = offset+5;
        input.push(ItemKind::InlineBoxEnd {
            node, padding_end:z, border_end:z, margin_end:z,
        }, end..end, 0);
    }
    input
}
