"""Require the live keyframe adapter to depend on each K reply."""
from pathlib import Path
import shutil
import subprocess
from capture import compile_driver, here, rust
from adapter.install_styles import frame_bridge


def run_fold_diff(work):
    shutil.copyfile(here/'fold_diff.rs',work/'fold_diff.rs')
    shutil.copyfile(here/'adapter/fold_graph.rs',work/'project.rs')
    (work/'adapter_fold.rs').write_text(frame_bridge((rust/'keyframes.rs').read_text()))
    attrs=(here.parents[1]/'tags/oracle/adapter/attrs.rs').read_text()
    (work/'attrs_fold.rs').write_text(attrs[:attrs.index('    pub fn fixed(')]+'}\n')
    helper=(here/'adapter/helpers.rs').read_text()
    start=helper.index('pub(crate) fn text(')
    (work/'text_fold.rs').write_text(helper[start:helper.index('\n}',start)+2])
    source=(work/'abi/catalog.rs').read_text()
    faults=[]
    for name,value in [('cl_styles_fold_next','0'),('cl_styles_fold','1'),
                       ('cl_styles_class_find','0'),('cl_styles_fold_grow','false'),
                       ('cl_styles_tokens','0'),('cl_styles_fold_diagnostic','0'),
                       ('cl_styles_fold_budget','0')]:
        start=source.index('pub fn '+name+'(')
        call=source.index('    let st = unsafe { laser_'+name+'(',start)
        end=source.index('    Ok(out_ret)',call)
        skip,replace='skip_'+name,'replace_'+name
        faults.extend((skip,replace))
        source=(source[:call]+f'''
    let fault = std::env::args().nth(1).unwrap_or_default();
    if fault=="{skip}" {{ eprintln!("{skip}"); return Ok({value}); }}
'''+source[call:end]+f'''
    if fault=="{replace}" {{ eprintln!("{replace}"); return Ok({value}); }}
'''+source[end:])
    (work/'fold_abi.rs').write_text(source)
    compile_driver(work,'fold_diff','-L',work,'-l','static=catalog')
    control=subprocess.check_output([work/'fold_diff'],cwd=work,text=True).strip()
    assert control=='94 keyframe comparisons',control
    for fault in faults:
        p=subprocess.run([work/'fold_diff',fault],cwd=work,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=30)
        (work/(fault+'.log')).write_text(p.stdout)
        assert p.returncode and fault in p.stdout.splitlines() and 'panicked at' in p.stdout,(fault,p.stdout)
    print(control,len(faults),'faults refused',flush=True)
    return dict(control=control,refused=faults)
