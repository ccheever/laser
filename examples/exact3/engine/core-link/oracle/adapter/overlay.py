"""Build in an isolated workspace. Leave every test path and Cargo lock intact."""
from pathlib import Path
import os, re, shutil

def body(text,name,replacement):
    start=text.index('fn '+name+'(')
    end=text.index('\n}',start)
    return text[:text.index('{',start)+1]+'\n    '+replacement+text[end:]

def prepare(root,rust,work):
    dest=work/'workspace'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=dest/'engine/core-link/src'
    base=rust/'engine/core-link/src'
    adapter=root/'oracle/adapter'
    lib=(base/'lib.rs').read_text()
    start=lib.index('fn driver(')
    end=lib.index('\n}',start)+2
    lib=lib[:start]+(adapter/'driver.rs').read_text()+lib[end:]
    (src/'lib.rs').write_text(lib+'\nmod bridge;\n')
    shutil.copyfile(adapter/'development.rs',src/'development.rs')
    (src/'bridge.rs').write_text('pub(crate) use cl_abi::ffi;\n'+(root/'oracle/projection.rs').read_text())
    shutil.copyfile(adapter/'tier2.rs',src/'tier2.rs')
    pred=(base/'predicates.rs').read_text()
    for suffix,fields in [('images','kinds'),('vectors','kinds'),('native_views','kinds'),
                          ('paragraphs','kinds parents'),('color_scheme','styles'),('accent_color','styles')]:
        name='plan_uses_'+suffix
        args=', '.join('&crate::bridge::'+f+'(p)' for f in fields.split())
        pred=body(pred,name,'crate::bridge::ffi::cl_'+name+'('+args+').unwrap()')
    tagged='let q=crate::bridge::Query::tier2(p,&Default::default()); crate::bridge::ffi::cl_plan_uses_{}(&q.a,&q.text).unwrap()'
    pred=body(pred,'plan_uses_video',tagged.format('video'))
    (src/'predicates.rs').write_text(pred)
    fonts=(base/'fonts.rs').read_text()
    counts='p.faces.len() as u32,p.families.len() as u32,p.stacks.len() as u32'
    for suffix,more in [('custom_fonts',''),('font_typography',',&crate::bridge::styles(p)'),
                        ('android_typography',',&crate::bridge::styles(p),&crate::bridge::kinds(p),&crate::bridge::parents(p)')]:
        name='plan_uses_'+suffix
        fonts=body(fonts,name,'crate::bridge::ffi::cl_'+name+'('+counts+more+').unwrap()')
    fonts=body(fonts,'plan_uses_select',tagged.format('select'))
    fonts=body(fonts,'serialize_custom_font_stacks','''
    let q=crate::bridge::font_rows(plan);
    let mut buf=vec![0;128];
    loop {
        let n=crate::bridge::ffi::cl_serialize_custom_font_stacks(&q.a,&q.text,&mut buf).unwrap();
        match n {
            0=>return None,
            u32::MAX=>buf.resize(buf.len().checked_mul(2).unwrap(),0),
            _=>{buf.truncate(n as usize);return Some(buf)}
        }
    }''')
    (src/'fonts.rs').write_text(fonts.replace('use std::fmt::Write;',''))
    return dest

def integrate(root,rust,work,run,evidence):
    dest=prepare(root,rust,work)
    abi=work/'abi'
    run(3,'rustc','--edition=2021','--crate-type=rlib','--crate-name=cl_abi','-O','abi/cl.rs',
        '-Lnative=abi','-lstatic=cl','-o','abi/libcl_abi.rlib')
    os.environ.update(CL_ABI=str(abi),RUSTC_WORKSPACE_WRAPPER=str(root/'oracle/adapter/compiler.py'))
    def suite(pkg,args):
        log=run(3,'cargo','test','--offline','--locked','--no-fail-fast','-p',pkg,
                *args,cwd=dest,scope='mixed adapter, no whole-crate bypass')
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        assert counts
        evidence['rungs']['3'][-1].update(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,c) for c in counts]))))
    suite('exact-core-link',['--lib','--bins']+sum([['--test',t] for t in
            ['colour_roles_admission','column','components','link_map','product_native','tier2_selected']],[]))
    suite('exact-core-products',[])
