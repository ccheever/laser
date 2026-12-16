// Added only to the extra recording binary. The independent suite builds
// the original file byte for byte on both sides of the adapter.
use exact_text::lines::{LineRange, PreparedCore, TextBlockMetrics};
use std::io::Write;
std::thread_local! {
    static WRITER: std::cell::RefCell<std::fs::File> = {
        let dir = std::path::PathBuf::from(std::env::var_os("WALK_TRACE").unwrap());
        let path = dir.join(std::thread::current().name().unwrap().to_owned());
        std::cell::RefCell::new(std::fs::File::create(path).unwrap())
    };
}
fn trace_row(row: &[u32]) {
    let mut bytes = Vec::new();
    for v in row {
        bytes.extend(v.to_le_bytes());
    }
    WRITER.with_borrow_mut(|f| f.write_all(&bytes).unwrap());
}

trait TraceWalk {
    fn record_walk(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
        cb: impl FnMut(LineRange),
    ) -> WalkOutcome<TextBlockMetrics>;
    fn record_block(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> WalkOutcome<TextBlockMetrics>;
    fn record_tight(
        &self,
        max: LayoutUnit,
        precision: LayoutUnit,
        shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> Result<LayoutUnit, TightWidthNeedsShaper>;
}

fn trace_metrics(tag: u32, o: WalkOutcome<TextBlockMetrics>) {
    let m = o.into_inner();
    trace_row(&[
        tag,
        o.is_exact() as u32,
        m.line_count as u32,
        m.height.raw() as u32,
        m.max_line_width.raw() as u32,
    ]);
}

impl TraceWalk for PreparedCore {
    fn record_walk(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
        mut cb: impl FnMut(LineRange),
    ) -> WalkOutcome<TextBlockMetrics> {
        trace_row(&[
            0,
            offer.width.raw() as u32,
            offer.indent.raw() as u32,
            offer.filter as u32,
            shaper.is_some() as u32,
        ]);
        let o = self.walk_line_ranges(offer, shaper, |r| {
            trace_row(&[
                1,
                r.cells.0 as u32,
                r.cells.1 as u32,
                r.bytes.0 as u32,
                r.bytes.1 as u32,
                r.source.0 as u32,
                r.source.1 as u32,
                r.used.raw() as u32,
                r.height.raw() as u32,
                r.baseline.raw() as u32,
                r.forced as u32,
                r.next.cell as u32,
            ]);
            cb(r);
        });
        trace_metrics(2, o);
        o
    }
    fn record_block(
        &self,
        offer: LineOffer,
        shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> WalkOutcome<TextBlockMetrics> {
        trace_row(&[
            3,
            offer.width.raw() as u32,
            offer.indent.raw() as u32,
            offer.filter as u32,
            shaper.is_some() as u32,
        ]);
        let o = self.measure_block(offer, shaper);
        trace_metrics(4, o);
        o
    }
    fn record_tight(
        &self,
        max: LayoutUnit,
        precision: LayoutUnit,
        shaper: Option<&mut (dyn Shaper + '_)>,
    ) -> Result<LayoutUnit, TightWidthNeedsShaper> {
        trace_row(&[
            5,
            max.raw() as u32,
            precision.raw() as u32,
            shaper.is_some() as u32,
        ]);
        let result = self.tight_width_exact(max, precision, shaper);
        trace_row(&[
            6,
            result.is_ok() as u32,
            result.map_or(0, |v| v.raw()) as u32,
        ]);
        result
    }
}
