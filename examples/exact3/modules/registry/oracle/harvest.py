from pathlib import Path
import shutil

def install(crate):
    dest = crate/'examples'
    dest.mkdir(exist_ok=True)
    for f in Path('oracle').glob('codec*.inc'): shutil.copyfile(f,dest/f.name)
    shutil.copyfile('oracle/capture.rs',dest/'capture.rs')
    (dest/'capture').mkdir(exist_ok=True)
    shutil.copyfile('vendor/schema/oracle/adapter/rows.rs',dest/'capture/rows.rs')
    f=dest/'capture.rs'
    f.write_text(f.read_text().replace('mod rows;', '#[path="capture/rows.rs"] mod rows;'))
    src=(crate/'src/tests.rs').read_text()
    def case(start):
        a=src.index('fn '+start)
        return src[a:src.index('\n}',a)+2]
    e14=case('e14_beta_').replace('build_toolchain_manifest(', 'manifest(').replace('sanitize_public_release_record(', 'sanitize(')
    first=case('seeded_declaration_drift').split('    let errs =')[0]+'    declaration(clipboard);\n}'
    last=case('declaration_drift_detects')
    last=last[:last.index('        let errors =')]+'''        let schema=schemas.iter().find(|s|s.package_id==format!("@exact/{package}")).unwrap();
        declaration(schema);
    }
'''+last[last.index('    fn cpus'):]
    (dest/'fixtures.inc').write_text('\n'.join('fn '+name+'() {'+text.split('() {',1)[1]
        for name,text in [('harvested_manifest',e14),('drift_result',first),('drift_fields',last)]))

def measure(crate,native):
    dest=crate/'examples'
    adapter=Path('oracle/adapter/lib.rs').read_text()
    bridge=adapter[adapter.index('fn unpack'):adapter.index('fn tier(')]
    bridge+=adapter[adapter.index('pub fn sanitize_'):adapter.index('const DECLARATIONS_DIR')]
    (dest/'measure.rs').write_text(Path('oracle/measure.rs').read_text().replace('// BRIDGE',bridge))
    shutil.copyfile(native/'registry.rs',dest/'capture/k.rs')
