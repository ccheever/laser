extern crate alloc;
#[allow(dead_code)]
mod exact_scene { pub mod exgl { include!("exgl.rs"); } }
// The check appends Apple's unchanged encode_raw_exgl below. Both paths
// use the real layout types and the same scene encoder.
use exact_layout::{FontId, Glyph};
use exact_layout_unit::LayoutUnit as Unit;
use exact_scene::exgl::{encode_v1, ExglGlyph, ExglLine, ExglRun};
use exact_text::lines::{Line, PlacedGlyph};
use laser_ct::ffi::*;

fn compare(line: Line, size: f32) -> usize {
    let mut expected = Vec::new();
    encode_raw_exgl(&mut expected, std::slice::from_ref(&line), size);
    let geometry = [line.origin, line.block, line.baseline, line.used, line.height].map(Unit::raw);
    let input: Vec<_> = line.glyphs.iter().map(|g| CtPlacedGlyph {
        face: g.font.0, size_bits: g.font.size().to_bits(), gid: g.glyph.id,
        x_raw: g.inline.raw(), baseline: g.baseline.raw(),
        x_offset: g.glyph.x_offset, y_offset: g.glyph.y_offset, advance: g.glyph.advance,
        source_start: g.source.start as u32, source_end: g.source.end as u32,
    }).collect();
    let mut lines = [CtDrawLine::default()];
    let mut runs = vec![CtDrawRun::default(); input.len()];
    let mut glyphs = vec![CtDrawGlyph::default(); input.len()];
    assert!(ct_client_draw(&geometry, &input, size.to_bits(), &mut lines, &mut runs, &mut glyphs).unwrap());
    let row = lines[0];
    let mut out = ExglLine {
        origin_x: row.origin_x, origin_y: row.origin_y, baseline: row.baseline,
        used: row.used, height: row.height, runs: Vec::new(),
    };
    for r in &runs[row.first as usize..(row.first+row.count) as usize] {
        out.runs.push(ExglRun {
            face_index: r.face, size_bits: r.size_bits,
            glyphs: glyphs[r.first as usize..(r.first+r.count) as usize].iter()
                .map(|g| ExglGlyph {gid: g.gid.try_into().unwrap(), x:g.x, y:g.y, advance:g.advance,
                    source_start:g.source_start, source_end:g.source_end}).collect(),
            ..Default::default()
        });
    }
    let mut actual = Vec::new();
    encode_v1(&[out], &mut actual);
    assert_eq!(actual, expected, "geometry={geometry:?} input={input:?}");
    row.count as usize
}

fn main() {
    let mut seed = 0xac13fc14u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let (mut lines, mut runs, mut glyphs) = (0,0,0);
    for i in 0..4096 {
        let size = [12.0, 17.5, 28.0, 96.0][i%4];
        let mut cells = Vec::new();
        for j in 0..(i%33) as u32 {
            let face = match i%4 { 0 => 0, 1 => j%2, 2 => j/3, _ => next()%7 };
            let id = [0, 65535, 65536, u32::MAX, next() & 65535][j as usize%5];
            cells.push(PlacedGlyph {
                glyph: Glyph {id, advance: 5.5, x_offset: (next() as i16) as f32 / 512.,
                    y_offset: (next() as i16) as f32 / 512., cluster:j},
                source: (j as usize)..(j as usize+1),
                font: FontId(face).at_size(size + (j%2) as f32),
                inline: Unit::from_raw(next() as i32), baseline: Unit::from_raw(next() as i32),
            });
        }
        glyphs += cells.len();
        let line = Line {
            bytes: 0..0, source: 0..0, block: Unit::from_raw(next() as i32),
            origin: Unit::from_raw(next() as i32), baseline: Unit::from_raw(next() as i32),
            used: Unit::from_raw(next() as i32), height: Unit::from_raw(next() as i32),
            available: Unit::ZERO, scrollable_width: Unit::ZERO, selection_extension: None,
            discretionary: None, forced: false, empty_inline_line: false, hanging: None,
            shifted_baselines: false, glyphs: cells, text_ranges: vec![], atomics: vec![],
            pieces: vec![], shape_failure: None,
        };
        runs += compare(line, size);
        lines += 1;
    }
    println!("draw_lines {lines} draw_runs {runs} draw_glyphs {glyphs}");
}
