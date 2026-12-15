"""Run the unmodified arrival example in a native test driver for both cfg values."""
import json,os
from pathlib import Path

def arrival(run,work,overlay,native):
    game=overlay/'game'
    probe=game/'2d/tests/g2_arrival.rs'
    assert not probe.exists()
    row,=[s.split() for s in (work/'vectors.txt').read_text().splitlines() if s.startswith('example ')]
    digest=int(row[1]) | (int(row[2])<<32)
    probe.write_text(f'extern crate {native} as k;\nconst DIGEST:u64={digest};\n'+'''#[path="../examples/picture_wait_wasm.rs"]
mod example;
#[test]
fn arrival() { let expected=example::picture_arrived(); assert_eq!(expected,1); assert_eq!(picture::run(),expected); }
#[test]
fn hash_line() {
    let mut bytes=[0;19];
    assert!(k::g2_hash_line(&mut bytes).unwrap());
    assert_eq!(&bytes[..],format!("{:#018x}\\n",DIGEST).as_bytes());
}
#[path="../examples/text_layout_hash_wasm.rs"]
mod exported;
#[test]
fn hash_export() {
    assert_eq!(k::g2_text_layout_hash().unwrap(),DIGEST);
    assert_eq!(exported::text_layout_hash(),DIGEST);
}
''')
    pages=Path(__file__).with_name('pages.rs').read_text()
    with probe.open('a') as f: f.write('#[path="."] mod pages {\n'+pages+'\n}\n')
    with probe.open('a') as f: f.write('mod picture {\n'+Path(__file__).with_name('picture.rs').read_text()+'\n}\n')
    results={}
    try:
        for waiting in [False,True]:
            name='waiting' if waiting else 'ready'
            trace=work/('trace-'+name)
            trace.mkdir()
            os.environ['G2_VISITS']=str(trace)
            args=['--','--cfg','exact_particles_small']
            if waiting: args+=['--cfg','exact_picture_wait','--cfg','exact_particles_report']
            report=run('cargo','rustc','--offline','--locked','--message-format=json','-p',
                       'exact-game-2d','--test','g2_arrival',*args,cwd=game)
            artifacts=[json.loads(row) for row in report.splitlines() if row.startswith('{')]
            exe,=[a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='g2_arrival']
            output=run(exe)
            assert f'{3+pages.count("#[test]")} passed; 0 failed' in output
            visited=sorted({row.split('\t')[2] for path in trace.iterdir() for row in path.read_text().splitlines()})
            assert visited and ('g2_wait' in visited)==waiting and ('g2_arrived' in visited)==waiting,visited
            assert {'g2_picture_page','g2_picture_next','g2_picture_result','g2_hash_line','g2_text_layout_hash','g2_text_layout_digest'} <= set(visited)
            assert {'g2_packet_size','g2_frame_packet','g2_lantern','g2_layered','g2_particle_page'} <= set(visited)
            results[name]=visited
    finally:
        probe.unlink()
        os.environ['G2_VISITS']=str(work/'visits')
    return results
