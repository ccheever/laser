"""Run the overlaid examples and the original picture arrival example in a native test driver for both cfg values."""
import json,os
from pathlib import Path

def arrival(run,work,overlay,native):
    game=overlay/'game'
    probe=game/'2d/tests/g2_arrival.rs'
    assert not probe.exists()
    row,=[s.split() for s in (work/'vectors.txt').read_text().splitlines() if s.startswith('example ')]
    digest=int(row[1]) | (int(row[2])<<32)
    samples=(work/'vectors.txt').read_text().splitlines()
    slots=[int(s.split()[2]) for s in samples if s.startswith('hudbase ')]
    assert len(slots)==256
    probe.write_text(f'extern crate {native} as k;\nconst DIGEST:u64={digest};\nconst SLOTS:&[u32]=&{slots};\n'+'''#[path="../src/g2_picture_reference.rs"]
mod example;
#[path="../examples/picture_wait_wasm.rs"]
mod picture;
#[test]
fn hud_slots() {
    for (i,expected) in SLOTS.iter().enumerate() {
        assert_eq!(exact_game_2d::probe_base_part(u8::try_from(i).unwrap()),*expected);
    }
}
#[test]
fn atlas_pixels() {
    use exact_game_2d::{Atlas, Blend, Order};
    assert_eq!(Order::default(), Order::Key(0));
    assert_eq!(Blend::default(), Blend::Opaque);
    let err=std::panic::catch_unwind(|| Atlas::new([1<<31,1<<31],[0,0],vec![])).err().unwrap();
    assert_eq!(err.downcast_ref::<&str>(),Some(&"attempt to multiply with overflow"));
    let a=Atlas::new([2,2],[2,2],(0..16).collect());
    assert_eq!(a.size(),[2,2]);
    for i in 0..4 {
        let expected:[u8;4]=std::array::from_fn(|j|u8::try_from(i*4+j).unwrap());
        assert_eq!(a.colour(u32::try_from(i).unwrap()),expected);
    }
    for (cell,expected) in [(4,"range end index 20"),(5,"range start index 20")] {
        let err=std::panic::catch_unwind(||a.colour(cell)).unwrap_err();
        assert_eq!(err.downcast_ref::<String>().unwrap(),&format!("{expected} out of range for slice of length 16"));
    }
}
#[test]
fn arrival() { let expected=example::picture_arrived(); assert_eq!(expected,1); assert_eq!(picture::picture_arrived(),expected); }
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
    from .examples import pages,console
    output_line=console(run,work,game,digest)
    with probe.open('a') as f:
        for stem in pages: f.write(f'#[path="../examples/{stem}.rs"] mod {stem};\n')
    import re
    results={}
    totals={}
    probe_tests=probe.read_text().count('#[test]')+sum(
        (game/'2d/examples'/(stem+'.rs')).read_text().count('#[test]') for stem in pages)
    try:
        for waiting in [False,True]:
            name='waiting' if waiting else 'ready'
            trace=work/('trace-'+name)
            trace.mkdir()
            os.environ['G2_VISITS']=str(trace)
            args=['--','--cfg','exact_particles_small']
            if waiting: args+=['--cfg','exact_picture_wait','--cfg','exact_particles_report','--cfg','exact_particles_arrival']
            report=run('cargo','rustc','--offline','--locked','--message-format=json','-p',
                       'exact-game-2d','--test','g2_arrival',*args,cwd=game)
            artifacts=[json.loads(row) for row in report.splitlines() if row.startswith('{')]
            exe,=[a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='g2_arrival']
            output=run(exe)
            totals[name]=int(re.search(r'test result: ok. (\d+) passed; 0 failed',output)[1])
            assert totals[name]==probe_tests-int(not waiting)
            by_test={}
            for path in trace.iterdir():
                for line in path.read_text().splitlines():
                    _,test,entry,*_=line.split('\t')
                    by_test.setdefault(test,set()).add(entry)
            for test,entry in [('lantern_sparks_wasm::lantern_page','g2_lantern'),
                               ('layered_wasm::layered_page','g2_layered'),
                               ('particles_wasm::particle_page','g2_particle_page')]:
                assert {entry,'g2_packet_size','g2_frame_packet'}<=by_test[test],test
            arrivals=by_test.get('particles_wasm::stationary_arrivals',set())
            if waiting:
                assert {'g2_arrival_next','g2_arrival_end','g2_frame_packet','g2_packet_size'}<=arrivals
            else:
                assert not arrivals
            assert {'g2_picture_page','g2_picture_assets','g2_picture_boot','g2_picture_next','g2_picture_result'}<=by_test['arrival']
            visited=sorted(set.union(*by_test.values()))
            assert {'g2_hud_base','g2_dimensions','g2_colour','g2_sprite'}<=set(visited)
            assert visited and ('g2_wait' in visited)==waiting and ('g2_arrived' in visited)==waiting,visited
            assert {'g2_picture_page','g2_picture_next','g2_picture_result','g2_hash_line','g2_text_layout_hash','g2_text_layout_digest'} <= set(visited)
            assert {'g2_packet_size','g2_frame_packet','g2_lantern','g2_layered','g2_particle_page'} <= set(visited)
            results[name]=visited
    finally:
        probe.unlink()
        os.environ['G2_VISITS']=str(work/'visits')
    return results,totals,output_line
