"""Stage only the three private modules in the disposable Cargo workspace."""
from pathlib import Path
import os, re, sys, shutil

oracle=Path(__file__).resolve().parent
tree=Path(os.environ['TMPDIR'])/'tree'
original=Path(os.environ['RUST_TREE'])/'web/src'
dest=tree/'web/src'

def read(name):
    return (oracle/(name+'.rs')).read_text()+'\n'

def instrument(source, name, statement):
    header=re.search(r'(?m)^([ ]*)(?:pub\(\w+\) )?fn '+name+r"\b[^{]*\{",source)
    start=header.end()
    end=source.index('\n'+header[1]+'}\n',start)
    ty=header[0].split('->')[-1][:-1].strip()
    return (source[:start]+'\nlet answer:'+ty+'=(||{'+source[start:end]+'\n})();\n'+statement+';\nanswer'+source[end:])

def write(name,source):
    out=dest/(name+'.rs')
    if source!=out.read_text():out.write_text(source)

def capture():
    bindings()
    (dest/'reference_inputs.rs').write_text((original/'url_inputs.rs').read_text()+
        '\n#[cfg(test)] pub(super) fn link(plan: &Plan, body: Code) -> bool {shared_href(plan,body,None)}\n')
    rows=read('adapter/rows')+read('record')
    codec=(original/'route_codec.rs').read_text()
    # The million generated cases need uninstrumented Rust methods. Their
    # bodies never append to the fixture capture.
    (dest/'plain_codec.rs').write_text(codec.rsplit('#[cfg(test)]',1)[0]+
        'use super::Packet;\n'+read('adapter/spec')+read('grammar'))
    shutil.copyfile(original/'route_locations.rs',dest/'plain_locations.rs')
    for name,stmt in [
        ('emit_codec','save(0,pack_spec(spec),&answer)'),
        ('emit_js','save(4,pack_expr(self),&answer)'),
        ('from_plan','save(5,pack_plan(plan,None),pack_spec(&answer).0)'),
        ('emit_guards','if let Ok(s)=&answer {save(6,pack_plan(plan,Some(reached)),s)}'),
        ('plan_needs_encoder','save(15,pack_plan(plan,None),[answer as u8])'),
    ]:codec=instrument(codec,name,stmt)
    test=(original/'route_codec_tests.rs').read_text()
    fixture=test[test.index('fn rich_codec_spec'):test.index('fn eval_js_codec')]
    guard=test.split('fn web_session_boots_without_navigation_api')[1].split('let source = ')[1].split('"#;')[0]+'"#;'
    extra='#[cfg(test)] mod samples {use super::*; const GUARD_SOURCE:&str='+guard+fixture+read('sample')+'}'
    write('route_codec',codec+'\n#[cfg(test)] use super::ROUTE_ENCODER;\n'+rows+read('adapter/plan')+read('adapter/spec')+extra+
        '#[cfg(test)] #[allow(dead_code)] #[path="plain_codec.rs"] mod plain_codec;\n'+
        '#[cfg(test)] #[allow(dead_code)] #[path="plain_locations.rs"] mod plain_locations;\n')
    locations=(original/'route_locations.rs').read_text()
    for name,stmt in [
        ('declared_rows','declarations(plan,&answer.0,&answer.1,&answer.2)'),
        ('location_params','parameters(plan,&answer)'),
        ('location_rows','selected(plan,&answer,params)'),
    ]:locations=instrument(locations,name,stmt)
    write('route_locations',locations+rows+read('adapter/plan')+read('adapter/location_input')+read('locations'))
    inputs=(original/'url_inputs.rs').read_text()
    inputs=instrument(inputs,'reads_in','save(11,inputs(plan,Some((code,arm)),false),[query_snapshot as u8,match answer { None=>0,Some("query")=>1,Some("fragment")=>2,Some("url")=>3,Some("query or fragment")=>4,_=>unreachable!()}])')
    inputs=instrument(inputs,'shared_hrefs','save(12,inputs(plan,None,true),answer.iter().flat_map(|id|id.0.to_le_bytes()).collect::<Vec<_>>())')
    inputs=instrument(inputs,'needed','save(16,inputs(plan,None,false),[answer as u8])')
    inputs=instrument(inputs,'admit','save_admit(plan,query_snapshot,&answer)')
    inputs=instrument(inputs,'reject','save_reject(input,site,&answer)')
    write('url_inputs',inputs+rows+read('adapter/inputs')+read('probe')+
        '#[cfg(test)] #[allow(dead_code)] #[path="reference_inputs.rs"] mod original_inputs;\n'+read('generated'))

def restore():
    for name in ['web/Cargo.toml','Cargo.lock']:
        shutil.copyfile(original.parents[1]/name,tree/name)
    for name in ['route_codec' ,'route_locations','url_inputs']:
        write(name,(original/(name+'.rs')).read_text())

def bindings():
    library=Path(os.environ['TMPDIR'])/'joined'
    ffi=tree/'web/routespec-ffi'
    ffi.mkdir(exist_ok=True)
    (ffi/'Cargo.toml').write_text('[package]\nname="routespec-ffi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="webjoined.rs"\n')
    shutil.copyfile(library/'abi/webjoined.rs',ffi/'webjoined.rs')
    (ffi/'build.rs').write_text('''fn main() {
        let path=env!("ROUTESPEC_LIB");
        println!("cargo:rustc-link-search=native={path}");
        println!("cargo:rustc-link-lib=static=webjoined");
        println!("cargo:rerun-if-changed={path}/libwebjoined.a");
    }''')
    manifest=(original.parent/'Cargo.toml').read_text()
    (tree/'web/Cargo.toml').write_text(manifest.replace('[dependencies]', '[dependencies]\nroutespec-ffi={path="routespec-ffi"}'))
    lock=(original.parents[1]/'Cargo.lock').read_text()
    marker='name = "exact-static-web"\nversion = "0.1.0"\ndependencies = ['
    assert marker in lock
    (tree/'Cargo.lock').write_text(lock.replace(marker,marker+'\n "routespec-ffi",')+
        '\n[[package]]\nname = "routespec-ffi"\nversion = "0.1.0"\n')
def adapt():
    bindings()
    common='#![allow(dead_code)]\n'+read('adapter/transport')+read('adapter/rows')
    routes=read('adapter/plan')
    source=(original/'route_codec.rs').read_text()
    declarations=source[source.index('/// Declared parameter'):source.index('impl CodecSpec')]
    write('route_codec',common+'use crate::plan::Plan;\n#[cfg(test)] use serde_json::json;\n'+declarations+routes+read('adapter/spec')+read('adapter/codec'))
    write('route_locations',common+routes+read('adapter/location_input')+read('adapter/locations'))
    write('url_inputs',common+read('adapter/inputs')+read('adapter/url'))

if __name__=='__main__':globals()[sys.argv[1]]()
