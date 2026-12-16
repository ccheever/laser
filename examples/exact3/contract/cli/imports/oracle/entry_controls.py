"""Probe every installed binding for both absence and discarded results."""
import hashlib, json, re
from group_runner import work, oracle, evidence, run

# Scalar projections of small Rust cases at the ABI. Out buffers are
# checked separately by the ordinary replay and differential tests.
cases={
    'cli_import_unknown':('b"a",b"b",b"",&[],&[],&mut [],&mut [],&mut [],&mut [0;256]','"`a` declares no component, shape, style, function, keyframes, or timeline `b`; this file declares nothing that can be used".len() as i64'),
    'cli_path_join':('b"/a",b"b",&mut [0;4]','4u32'),
    'cli_package_json':('2,b"{}",b"",&mut [0;14],&mut [0;2],&mut [0;130]','"index.contract".len() as i64'),
    'cli_inspect_manifest':('3,br#"{"name":"lib"}"#,b"",b"/p",&mut [0;128],&mut [0;160],&mut [0;160],&mut [0;160],&mut [0;160],&mut [0;3]','"/p/lib.forma".len() as i64'),
    'cli_namespace':('b"@a/lib"','3i64'),
    'cli_import_metadata':('b"{}",&mut [0;2],&mut [0;5]','0i64'),
    'cli_import_ids':('false,b\"aba\",&[1,2,3],&mut [0;3],&mut [0;3]','2i64'),
    'cli_entry_inside':('b"/a",b"/a/b"','Path::new("/a/b").starts_with("/a")'),
    'cli_read_entry_source':('true,false,false','1u32'),
    'cli_read_relative':('b"file",0,&mut [0;2]','2u32'),
    'cli_home':('b"lib",b"x",true,&mut [0;5]','format!("{}/{}","lib","x").len() as i64'),
    'cli_home_manifest':('b"/a/b",b"/a",b"",false','Path::new("/a/b").starts_with("/a")'),
    'cli_named_home':('b"/a",b"/a",b"",false','0u32'),
    'cli_library_owner':('b"/a/x",b"/a",&[2]','0i64'),
    'cli_library_read':('true,false','false'),
    'cli_library_target':('b"lib",b"lib/x"','"lib/".len() as i64'),
    'cli_packages':('&[1,2,1],&mut [0;3]','[1,2,1].into_iter().collect::<std::collections::HashSet<_>>().len() as i64'),
    'cli_import_namespace_conflict':('b"@a/p",b"p"','"@a/p".rsplit("/").next()==Some("p")'),
    'cli_import_read':('b"/x",b"/y",b"",true,true,false,false','2u32'),
    'cli_apply_uses':('b"a",b"",&[],&mut [0;1]','"a".len() as i64'),
    'cli_import_reaches':('0,1,&[1,1],&[1]','1i64'),
    'cli_import_scopes':('&[1,1],&[1],&mut [0;2]','2i64'),
    'cli_reached_with_fixes':('1,b"/",b"\\x01\\x01",&[0,0],&[],b"/a",&[0,1,2,1],&[1],&mut [0;2],&mut [0;1]','2i64'),
    'cli_scope_of':('true,true,false','1u32'),
    'cli_compiler_call':('b"path",false','matches!("path","path"|"t"|"formatId")'),
    'cli_described':('b"p",b"x",&[1],&mut [0;24]','format!("`use {} from \\"{}\\"`","x","p").len() as i64'),
    'cli_name_error':('1,2,3,&mut [0;6]','true'),
    'cli_refused_hides':('b"type-arity",b"`x` takes 2",b"x",b"fn",false,false,0,0,0,0,1','"`x` takes 2".starts_with("`x` takes ")'),
    'cli_refused_join':('0,1,false,&[1,2,3,4,5,6],&[],&mut [0;1]','1i64'),
    'cli_import_suppression':('b"",&[0],&[],&[],&mut []','true'),
    'cli_link_members':('b"./a.contract"','"./a.contract".starts_with("./") && "./a.contract".ends_with(".contract")'),
    'cli_listed_by':('2,&[1,0],&mut [0;2]','true'),
    'cli_prepare_members':('&[1],&[],&mut [0;3]','3i64'),
    'cli_member_duplicate':('&[0,0],&[1,2],&mut [0;2]','1i64'),
    'cli_member_deferred':('false,true,true,true','true'),
    'cli_member_outer':('0,&[1,2],&[0,1],&[],&mut [0;2]','1i64'),
    'cli_splice_members':('&[0,2],&mut [0;2]','true'),
    'cli_standalone_members':('false,false,b"",b"",&mut [0],&mut []','0i64'),
    'cs_splice':('&[],&[0;8],&[0;8],&[],&[0;8],&mut [],&mut [0;8]','true'),
}

def installed():
    # Key the reviewed adapter bodies independently of archive paths or
    # build IDs. A call followed by a return of an old Rust body also
    # changes the body, even when the test output and call trace agree.
    found={}
    hashes={}
    for source in sorted((work/'tree/contract/cli/src/sources').glob('*.rs')):
        body=source.read_text().split('// K library ')[0]
        for name in re.findall(r'\b(?:cli_k::(?:binding::|metadata::|manifest::|exports::|choices::|fix_walk::|name_table::)?|k::)((?:cli_|cs_)\w+)\(',body):
            found[name]=source.name
            hashes[source.name]=hashlib.sha256(body.encode()).hexdigest()
    assert set(found)==set(cases),set(found)^set(cases)
    return found,hashes

def controls():
    found,hashes=installed()
    assert hashes==json.loads((oracle/'adapter-bodies.json').read_text()), 'installed adapter code changed'
    source=['''use std::path::Path;
use std::sync::atomic::{AtomicBool,Ordering};
static CALLED: AtomicBool=AtomicBool::new(false);
static ALTER: AtomicBool=AtomicBool::new(false);
''']
    calls={}
    for module in ['imports','choices','exports','manifest','metadata','binding','fix_walk','name_table']:
        body=(work/'abi'/(module+'.rs')).read_text()
        def observe(m):
            name=m[1]
            if name not in found: return m[0]
            assert name not in calls
            calls[name]=module
            return m[0]+'''
    crate::CALLED.store(true,crate::Ordering::Relaxed);
    if crate::ALTER.load(crate::Ordering::Relaxed) { out_ret = !out_ret; }
'''
        body=re.sub(r'let st = unsafe \{ laser_((?:cli_|cs_)\w+)\(.*?;\n',observe,body)
        source.append('mod '+module+' {\n'+body+'\n}')
    assert set(calls)==set(found)
    source.append('''fn main() {
    let args:Vec<_>=std::env::args().collect();
    let mode=&args[1];
    let name=&args[2];
    for alter in [false,true] {
        ALTER.store(alter,Ordering::Relaxed);
        CALLED.store(false,Ordering::Relaxed);
        match name.as_str() {''')
    for name,(args,expected) in cases.items():
        source.append(f'''
            "{name}"=>{{
                let rust={expected};
                let actual=if mode=="skip" {{rust}} else {{
                    let value={calls[name]}::{name}({args}).unwrap();
                    if mode=="discard" {{rust}} else {{value}}
                }};
                if !CALLED.load(Ordering::Relaxed) {{
                    println!("omitted {{name}}");std::process::exit(7);
                }}
                if !alter {{assert_eq!(actual,rust,"{{name}}")}}
                else if actual==rust {{
                    println!("discarded {{name}}");std::process::exit(8);
                }}
            }},''')
    source.append('''_=>panic!(),
        }
    }
}''')
    (work/'controls.rs').write_text('\n'.join(source))
    run(2,'entry_controls_build',['rustc','--edition=2024','-O','controls.rs','-L','native=.',
        '-l','static=imports','-l','static=choices','-l','static=exports','-l','static=manifest','-l','static=metadata','-l','static=binding','-l','static=fix_walk','-l','static=name_table','-o','entry_controls'])
    counts={}
    for name in sorted(calls):
        run(2,'entry_'+name,['./entry_controls','control',name])
        for mode,code,why in [('skip',7,'omitted'),('discard',8,'discarded')]:
            msg=run(2,mode+'_'+name,['./entry_controls',mode,name],exits=(code,))
            assert msg.strip()==why+' '+name
            counts[mode]=counts.get(mode,0)+1
    evidence['entry_controls']=dict(entries=found,refused=counts,installed=hashes)
