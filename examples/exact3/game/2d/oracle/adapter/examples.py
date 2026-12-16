"""Stage the actual Cargo targets. Keep their fixture imports and public exports."""
import json,re,os
from pathlib import Path

pages=['lantern_sparks_wasm','layered_wasm','particles_wasm']

def patch(directory,native):
    here=Path(__file__).parent
    link=f'\nextern crate {native} as k;\n'
    host=(here/'page_host.rs').read_text()
    for stem in pages:
        p=directory/(stem+'.rs')
        original=p.read_text()
        adapter=(here/p.name).read_text()
        names=r'pub extern "C" fn (\w+)\('
        assert re.findall(names,adapter)==re.findall(names,original)
        header=original[:original.index('#[no_mangle]')].rstrip().splitlines()
        while header[-1].startswith('///'): header.pop()
        if stem=='particles_wasm':
            # Preserve the original test helper. Redirect only the page
            # module in scratch and run the original loop as the oracle.
            fixture=directory.parent/'tests/particle_arrival/wasm.rs'
            src=fixture.read_text()
            prelude=src[:src.index('#[no_mangle]')].replace('"mod.rs"','"../tests/particle_arrival/mod.rs"').replace('"../common/mod.rs"','"../tests/common/mod.rs"')
            body=src[src.index('    let mut bytes'):src.index('    Box::leak')]
            reference='\n#[cfg(test)]\npub(super) fn reference_packet()->Vec<u8>{\n'+body+'    packet\n}\n'
            # A file directly under examples/ becomes an extra Cargo target.
            header=[line.replace('../tests/particle_arrival/wasm.rs','../src/g2_arrivals.rs') for line in header]
            (directory.parent/'src/g2_arrivals.rs').write_text(prelude+(here/'arrivals.rs').read_text()+reference)
        p.write_text('\n'.join(header)+link+host+adapter)
    picture=directory/'picture_wait_wasm.rs'
    reference=picture.read_text()
    # Only one no_mangle copy of the export may enter the test binary.
    (directory.parent/'src/g2_picture_reference.rs').write_text(reference.replace('#[no_mangle]', ''))
    body=(here/'picture.rs').read_text()
    assert re.findall(names,body)==re.findall(names,reference)==['picture_arrived']
    picture.write_text('#![allow(unexpected_cfgs)]'+link+body)
    console=directory/'text_layout_hash.rs'
    console.write_text(link+'''use std::io::Write;
fn main() {
    let mut line=[0;19];
    assert!(k::g2_hash_line(&mut line).unwrap());
    std::io::stdout().write_all(&line).unwrap();
}
''')

def console(run,work,game,digest):
    trace=work/'trace-console'
    trace.mkdir()
    os.environ['G2_VISITS']=str(trace)
    try:
        log=run('cargo','build','--offline','--locked','--message-format=json','-p',
                'exact-game-2d','--example','text_layout_hash',cwd=game)
        items=[json.loads(l) for l in log.splitlines() if l.startswith('{')]
        binary,=[a['executable'] for a in items if a.get('executable') and a['target']['name']=='text_layout_hash']
        output=run(binary)
        assert output==f'{digest:#018x}\n'
        assert any('\tmain\tg2_hash_line' in p.read_text() for p in trace.iterdir())
        return output.strip()
    finally:
        os.environ['G2_VISITS']=str(work/'visits')
