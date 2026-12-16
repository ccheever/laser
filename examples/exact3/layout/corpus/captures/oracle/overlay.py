"""Replace only the selected functions in a disposable Cargo workspace."""
from pathlib import Path
import runpy

def replace(s,name,body):
    start=s.index('{',s.index('fn '+name))
    return s[:start+1]+'\n    '+body+s[s.index('\n}',start):]

def install(src,original):
    support=runpy.run_path('captures/oracle/source.py')['support']
    folder=Path('captures/oracle')
    data=support()+(folder/'adapter.rs').read_text()+(folder/'store.rs').read_text()+''.join(f.read_text() for f in sorted((folder/'adapter').glob('*.rs')))
    (src/'lc_captures.rs').write_text(data)
    main=src/'main.rs'
    main.write_text(main.read_text()+'\nmod lc_captures;\n')
    b=(original/'browser.rs').read_text()
    (src/'browser.rs').write_text((folder/'browser.rs').read_text()+'\n'+b[b.index('#[cfg(test)]\nmod tests'):])
    s=(original/'captures.rs').read_text()
    for name,body in {
        'data_path(':'crate::lc_captures::data_path(env!("CARGO_MANIFEST_DIR"),name)',
        'path(':'crate::lc_captures::path(env!("CARGO_MANIFEST_DIR"),corpus,set)',
        'rotation(':'crate::lc_captures::rotation()',
        'atomic_write(':'crate::lc_captures::atomic_write(path,contents)',
        'load_both(':'crate::lc_captures::load_both(corpus)',
        'hex(':'crate::lc_captures::hex(bytes.as_ref())',
        'document_digest(':'crate::lc_captures::document_digest(corpus,&document.browser_html())',
        'frames_digest(':'crate::lc_captures::frames_digest(corpus,document,frames)',
        'is_digest(':'crate::lc::lc_captures_is_digest(field.as_bytes()).unwrap()',
        'header(':'crate::lc_captures::header(corpus,set,generation)',
        'generation(':'crate::lc_captures::digest(development,None,held_out)',
        'parse_both(':'crate::lc_captures::parse_both(corpus,development,held_out)',
        'parse_frames<':'crate::lc_captures::parse_frames(seed,fields)',
        'render(':'crate::lc_captures::render(frames,compared)',
        'browser_frames(':'crate::lc_captures::browser_frames(browser,set,seeds)',
        'body(':'crate::lc_captures::body(corpus,set,cases)',
        'record(':'crate::lc_captures::record(corpus)',
        'sample_drift(':'crate::lc_captures::sample_drift(corpus,set,stored,fresh)',
        'validate_sample(':'crate::lc_captures::validate_sample(rotation)',
        'sample(':'crate::lc_captures::sample(corpus,set,rotation)',
    }.items(): s=replace(s,name,body)
    s=s[:s.index('fn parse(corpus:')]+s[s.index('pub fn parse_frames'): ]
    (src/'captures.rs').write_text(s)
