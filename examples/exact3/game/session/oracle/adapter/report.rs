use crate::ffi;
use exact_game_core::data::SortScratch;
use exact_game_render_core::LookReport;

type ColourRow = ([u8; 4], u32, f32);

fn summary_counted(
    mut report: LookReport,
    _sort: &mut SortScratch,
    #[cfg(debug_assertions)] fault: exact_game_core::data::IndexFault,
) -> (LookReport, Vec<ColourRow>, (u64, u64)) {
    let [w, h] = report.pixels;
    let n = report.seen.len();
    let words = u32::try_from(n)
        .ok()
        .and_then(|m| m.checked_mul(8))
        .expect("report exceeds K row capacity");
    let pixels = w.checked_mul(h).expect("report exceeds K pixel capacity");
    let mut rows = Vec::with_capacity(words as usize);
    for s in &report.seen {
        let p = &s.placed;
        rows.extend([s.overlay as u32, p.layer as u32, u32::from_be_bytes(p.tint)]);
        rows.extend(p.rect.map(f32::to_bits));
        rows.push(p.depth.to_bits());
    }
    #[cfg(debug_assertions)]
    let slow = matches!(fault, exact_game_core::data::IndexFault::SortedVec);
    #[cfg(not(debug_assertions))]
    let slow = false;
    let mut order = vec![0; 2 * n];
    let mut colours = vec![0; 2 * n];
    let r = ffi::gs_colours(
        &rows,
        w,
        h,
        slow,
        &mut vec![0; pixels as usize],
        &mut order,
        &mut vec![0; 2 * n],
        &mut vec![0; 6 * n],
        &mut colours,
    )
    .unwrap();
    assert_eq!(r.ok, 1);
    let mut objects: Vec<_> = report.seen.drain(..).map(Some).collect();
    report.seen.extend(
        order
            .chunks_exact(2)
            .map(|p| objects[usize::try_from(p[1]).unwrap()].take().unwrap()),
    );
    let out = colours
        .chunks_exact(2)
        .take(r.count as usize)
        .map(|p| {
            (
                (p[0] as u32).to_be_bytes(),
                (p[1] >> 32) as u32,
                f32::from_bits(p[1] as u32),
            )
        })
        .collect();
    (report, out, (r.comparisons, r.moves))
}

pub(crate) fn bytes(report: LookReport, sort: &mut SortScratch) -> Vec<u8> {
    let (report, colours, _) = summary_counted(
        report,
        sort,
        #[cfg(debug_assertions)]
        exact_game_core::data::IndexFault::None,
    );
    let rects: Vec<_> = report
        .seen
        .iter()
        .flat_map(|s| s.placed.rect.map(f32::to_bits))
        .collect();
    let table: Vec<_> = colours
        .iter()
        .flat_map(|&(rgba, pixels, p)| {
            [
                u32::from_be_bytes(rgba) as u64,
                ((pixels as u64) << 32) | p.to_bits() as u64,
            ]
        })
        .collect();
    let [w, h] = report.pixels;
    let binary = cfg!(all(target_arch = "wasm32", not(debug_assertions)));
    let capacity = 256 + 128 * report.seen.len() as u64 + 160 * colours.len() as u64;
    let bytes = u32::try_from(capacity).expect("report exceeds K output capacity");
    let mut dst = vec![0; bytes as usize];
    let n = ffi::gs_report_bytes(
        report.tick.0,
        report.phase.to_bits(),
        w,
        h,
        &rects,
        &table,
        binary,
        &mut dst,
    )
    .unwrap();
    assert!(n > 0);
    dst.truncate(n as usize);
    dst
}
