"""Supplemental fixture replay only. Never counted as unmodified native tests."""
from pathlib import Path
import os, re, subprocess
import integration as it

def split_cases():
    # The original loop stops at the first panic. Run every branch separately
    # as well, retaining both assertions including the broken ordering seed.
    for rows in [8,64]:
        for arg in ['Text','Key','Hover']:
            for overtakes in ['true','false']:
                yield f"""
#[test]
fn supplemental_{arg}_{rows}_{overtakes}() {{
    let input = Input::{arg};
    let result = order(input,{rows},{overtakes});
    if {overtakes} {{
        assert_eq!(result, Err(format!("{{input:?}} ran a turn before its owner retired")));
    }} else {{
        result.unwrap();
    }}
}}
"""

def probe(run,tree,work,site,commands):
    _,flags,libs=it.artifacts(run,tree,True)
    manifest=tree/'apple/images'
    os.environ['CARGO_MANIFEST_DIR']=str(manifest)
    # Each arm gets its own throwaway crate. Keep the failing reference check
    # independent. Only adapt the old take signature and borrow in logging.
    suites=[]
    for name,root,out in [('reference',it.stage(tree,work/'diagnostic'),'stock_out'),
                          ('mixed',site,'adapter_out')]:
        src=root/'src'
        lib=src/'lib.rs'
        original='fn take(&mut self, accessible: bool) -> *mut c_void {'
        compatible='fn take(&mut self, access: impl Into<Option<bool>>) -> *mut c_void { let accessible=access.into().unwrap_or(false);'
        assert lib.read_text().count(original)==1
        lib.write_text(lib.read_text().replace(original,compatible))
        nav=src/'navigation_tests.rs'
        text=nav.read_text()
        before='        let engine = self.session().base.engine().unwrap();\n        assert_eq!('
        after='self.shown.scene.header.revision, turn.cause, turn.verdict'
        assert text.count(before)==text.count(after)==1
        nav.write_text(text.replace(before,'        let revision = self.shown.scene.header.revision;\n'+before)
                           .replace(after,'revision, turn.cause, turn.verdict'))
        assert (src/'input_order_tests.rs').read_bytes()==(manifest/'src/input_order_tests.rs').read_bytes()
        with (src/'input_order_tests.rs').open('a') as f:
            f.writelines(split_cases())
        os.environ['OUT_DIR']=str(work/out)
        link=['-L',work,'-lstatic=images','-lstatic=store'] if name=='mixed' else []
        exe=work/('probe_'+name)
        run(*flags,'--test','--crate-name','exact_apple_images',*link,
            *it.extern(libs,it.deps+' '+it.devdeps),lib,'-o',exe)
        args=[exe,'input_order_tests::','--include-ignored','--test-threads=1']
        commands.append(' '.join(map(str,args)).replace(str(work),'$BUILD'))
        p=subprocess.run(args,cwd=manifest,capture_output=True,text=True)
        assert p.returncode in (0,101),p.stderr[-1000:]
        report=p.stdout.strip().split('test result:')[0].strip().replace(str(root)+'/', 'apple/images/')
        report=re.sub(r' \(\d+\) panicked',' panicked',report)
        report=re.sub(r', [0-9.]+(?:ms|µs|s|ns)$',', <elapsed>',report,flags=re.M)
        print(name,report,flush=True)
        suites.append(report)
    assert it.failed_names(suites[0])==it.failed_names(suites[1])
    assert suites[0]==suites[1]
    return suites[0]
