"""Build a negative control outside the measured overlay using the original Rust bodies."""
from pathlib import Path
import os, re, shutil

def region(text, scope, name):
    start=text.index(scope) if scope else 0
    sig=re.search(r'(?m)^( *)(?:pub(?:\(super\))? )?fn '+name+r'(?:<[^>]+>)?\(',text[start:])
    assert sig,(scope,name)
    begin=text.index('{',start+sig.end())+1
    end=begin+re.search('\n'+sig[1]+'}\n',text[begin:]).start()
    return begin,end

def generate(d, installed):
    root=d/'fallback'
    src=root/'data/seam/src'
    rust=Path(os.environ['RUST_TREE'])/'data/seam/src'
    shutil.copytree(d/'integrated',root,symlinks=True,dirs_exist_ok=True)
    # These retained handles have different private representations. Restore
    # the entire original family, including derived Clone/Default and drop.
    shutil.copyfile(rust/'retirement.rs',src/'retirement.rs')
    for i,method in enumerate(installed):
        module,scope,name=method.rsplit('/',2)
        if module=='retirement':
            continue
        path=src/(module+'.rs')
        text=path.read_text()
        begin,end=region(text,scope,name)
        adapter=text[begin:end]
        assert f'seam_k::watch({i})' in adapter,method
        if module=='fetch_template' and name in ('pointer','graphql_error'):
            original=f'exact_js_value::declared::{name}(json'+(',pointer)' if name=='pointer' else ')')
        else:
            stock=(rust/(module+'.rs')).read_text()
            left,right=region(stock,scope,name)
            original=stock[left:right]
        # The two audited faults really call K with the caller's input,
        # discard the result, and then compute the untouched Rust answer.
        if method=='encoding//unbase64':
            original=f'let _trace=seam_k::watch({i});let _=seam_k::seam_encoding_unbase64(text.as_bytes(),&mut vec![0;text.len()]).unwrap();'+original
        if method=='auth//loopback_callback':
            original=f'let _trace=seam_k::watch({i});let _=seam_k::seam_auth_loopback(callback.as_bytes(),false,false).unwrap();'+original
        if method in ('grants//launch_names','grants//presence','grants//secrets','auth//query_pairs'):
            # Both paths return impl Iterator, with different concrete types.
            original='Box::new({'+original+'\n}) as Box<dyn Iterator<Item=_> + \'_>'
            adapter='Box::new({'+adapter+'\n}) as Box<dyn Iterator<Item=_> + \'_>'
        body=f'\n    if seam_k::stock({i}) {{\n'+original+'\n    } else {\n'+adapter+'\n    }'
        path.write_text(text[:begin]+body+text[end:])
    lib=root/'bindings/lib.rs'
    lib.write_text(lib.read_text()+'''
pub fn stock(id: usize)->bool {
    static CHOICE: std::sync::OnceLock<Option<usize>>=std::sync::OnceLock::new();
    if CHOICE.get_or_init(||std::env::var("SEAM_STOCK_ENTRY").ok()?.parse().ok())==&Some(id) {
        static HIT: std::sync::Once=std::sync::Once::new();
        HIT.call_once(||std::fs::write(std::env::var_os("SEAM_STOCK_MARK").unwrap(),id.to_string()).unwrap());
        true
    } else {false}
}
''')
    return root
