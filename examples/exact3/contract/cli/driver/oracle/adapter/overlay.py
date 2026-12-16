"""Replace only the selected lib.rs bodies in the build tree."""
entries = {
    'compile': 'driver::text(src)',
    'compile_path_in': 'driver::path(cx,path,None,1,false).0.map(|v|v.0).map_err(first)',
    'compile_path_source': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),2,false).0.map(|v|v.0).map_err(first)',
    'compile_path_all_in': 'driver::path(cx,path,None,3,mapped).0',
    'compile_path_source_all': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),4,mapped).0',
    'compile_path_all_warned_in': 'driver::path(cx,path,None,if surfaces {6} else {5},mapped)',
    'compile_path_mapped_in': 'driver::path(cx,path,None,7,true).0.map(|(p,m)|(p,m.unwrap())).map_err(first)',
    'compile_path_for_verification_in': '''driver::path(cx,path,None,8,true).0.map(|(p,m)| {
        let m=m.unwrap();
        debug_assert_eq!(m.caller_record_count(),0);
        (p,m)
    }).map_err(first)''',
    'compile_path_source_mapped': 'driver::path(&mut cx::CompileCx::empty(),path,Some(src),9,true).0.map(|(p,m)|(p,m.unwrap())).map_err(first)',
    'compile_path_all_inline': 'driver::path(&mut cx::CompileCx::empty(),path,None,10,mapped).0',
}

def replace(source,name,body):
    key='fn '+name+'('
    assert source.count(key)==1, name
    start=source.index('{',source.index(key))
    end=source.index('\n}',start)
    return source[:start+1]+'\n    '+body+source[end:]

def overlay(source):
    for name,body in entries.items():
        source=replace(source,name,body)
    return source+'\nmod driver;\n'
