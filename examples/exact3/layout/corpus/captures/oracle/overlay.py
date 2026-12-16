"""Replace only the selected functions in a disposable Cargo workspace."""
from pathlib import Path
import runpy

def replace(s,name,body):
    start=s.index('{',s.index('fn '+name))
    return s[:start+1]+'\n    '+body+s[s.index('\n}',start):]

def install(src,original):
    support=runpy.run_path('captures/oracle/source.py')['support']
    folder=Path('captures/oracle')
    data=support()+(folder/'adapter.rs').read_text()+(folder/'store.rs').read_text()
    (src/'lc_captures.rs').write_text(data)
    main=src/'main.rs'
    main.write_text(main.read_text()+'\nmod lc_captures;\n')
    b=(original/'browser.rs').read_text()
    b=replace(b,'frame(','crate::lc_captures::frame(&serde_json::to_vec(value).unwrap())')
    (src/'browser.rs').write_text(b)
    s=(original/'captures.rs').read_text()
    for name,body in {
        'data_path(':'crate::lc_captures::data_path(env!("CARGO_MANIFEST_DIR"),name)',
        'path(':'crate::lc_captures::path(env!("CARGO_MANIFEST_DIR"),corpus,set)',
        'rotation(':'crate::lc_captures::rotation()',
        'hex(':'crate::lc_captures::hex(bytes.as_ref())',
        'document_digest(' : '''let html=document.browser_html();
    let measure=if corpus.captures_column_fragments() {MEASURE_V5} else if corpus.current() {MEASURE_V4} else {MEASURE_V2};
    crate::lc_captures::digest(measure,corpus.current().then_some(crate::scroll_hosts::OBSERVATION),&html)''',
        'frames_digest(' : '''if corpus.current() {crate::lc_captures::digest(document,None,&compared(frames))}
    else {hex(render_frames(frames))}''',
        'is_digest(':'crate::lc::lc_captures_is_digest(field.as_bytes()).unwrap()',
        'header(':'crate::lc_captures::header(corpus,set,generation)',
        'generation(':'crate::lc_captures::digest(development,None,held_out)',
        'parse_both(' : '''let (dev,held)=crate::lc_captures::pair(corpus,development,held_out)?;
    Ok([parse(corpus, Set::Development,dev)?,parse(corpus,Set::HeldOut,held)?])''',
        'parse_frames<':'crate::lc_captures::parse_frames(seed,fields)',
        'render(':'crate::lc_captures::render(frames,compared)',
        'sample(':'crate::lc_captures::sample(corpus,set,rotation)',
    }.items(): s=replace(s,name,body)
    (src/'captures.rs').write_text(s)
