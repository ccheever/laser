from pathlib import Path

def span(source,a,b):
    start=source.index(a)
    return source[start:source.index(b,start)]

def metrics(src,linked=False,bench=False):
    held=(src/'held.rs').read_text()
    impl=span(held,'#[derive(Clone, Copy, Debug, PartialEq)]\npub struct FrameMetrics','pub fn png(')
    if linked:
        impl='use exact_game_native::held::{FrameMetrics,frame_metrics};\n'
    test=span(held,'fn frame_metrics_reports_luma','\n    }\n}')+'\n}\n'
    test=test.replace('frame_metrics(', 'sample(').replace('fn frame_metrics_reports_luma_percentiles_clipping_and_halves()', 'fn fixture()')
    driver=Path('oracle/metrics.rs').read_text()
    if bench:
        return impl+driver.split('fn main()')[0]+Path('oracle/bench.rs').read_text()
    return impl+test+driver

def codecs(src,linked=False):
    held=(src/'held.rs').read_text()
    png='use exact_game_native::held::png;\n' if linked else span(held,'pub fn png(', '\n}\n')+'\n}\n'
    return span(held,'const KEPT:', 'fn hash(')+png+Path('oracle/codecs.rs').read_text()

