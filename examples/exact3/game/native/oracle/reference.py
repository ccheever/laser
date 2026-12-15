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

def pacing(src):
    world=(src/'world.rs').read_text()
    window=(src/'window.rs').read_text()
    metal=(src/'metal.rs').read_text()
    return ('use std::time::{Instant,Duration};\n'+span(world,'const NANOS_PER_SECOND','/// The one view')+
        span(window,'fn period_from_millihertz','\n}')+'\n}\n'+span(metal,'const REPACE:', ';')+';\n'+
        span(metal,'fn restart_due','\n}')+'\n}\n'+Path('oracle/pacing.rs').read_text())

def writer(src):
    d=(src/'durable.rs').read_text()
    g=(src.parents[1]/'durable/src/lib.rs').read_text()
    return ('use std::{fs::{self,File,OpenOptions},io::{self,Write},path::Path};\n'
        +'#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+span(g,'pub enum Step {','\n}')+'\n}\n'
        +'#[derive(Clone,Copy,Debug,PartialEq,Eq)]\n'+span(g,'pub enum Refusal {','\n}')+'\n}\n'
        +span(d,'const TEMP:', 'const LOCK:')+span(d,'#[derive(Clone, Copy, Debug, PartialEq, Eq)]','impl DirectoryStore {')
        +d[d.index('fn refused('):]+Path('oracle/writer.rs').read_text())

def command(src,linked=False):
    body=(src/'lib.rs').read_text()
    return command_code(body,linked)+Path('oracle/command.rs').read_text()

def command_code(body,linked=False):
    if linked: return 'use exact_game_native::Command; use std::path::PathBuf;\n'
    macro=span(body,'macro_rules! seeds', '/// What a game gives the host')
    macro=span(macro,'macro_rules! seeds','            /// The session')+'        }\n    };\n}\n'+macro[macro.index('seeds! {'):]
    parse=span(body,'#[derive(Clone, Debug, Default, PartialEq)]\npub struct Command','    /// Whether the run')+'}\n'
    return 'use std::path::PathBuf;\n'+macro+parse
