"""Compare real adapter bodies with the pin and perturb completed K calls."""
from pathlib import Path
from controls import jni_substitutions
import json, os, re, subprocess

def compare(src,work,run):
    os.environ['ASH_SRC']=str(src)
    abi=work/'abi'
    os.environ['ASH_ABI']=str(abi)
    # Perturb one completed binding per subprocess. Never change the stock
    # module. A successful comparison in fault mode is a bypass.
    edits={'ash_packet':'row.at_ns ^= 1;', 'ash_origin':'origins[id as usize].x=1.0e100;',
           'ash_excursion':'out_ret = !out_ret;', 'ash_farther':'out_ret = !out_ret;'}
    jvm_edits={'ash_view_step':'if step==0 && insets { out_ret=2; }',
               'ash_view_reason':'if out_ret>0 { dest[0]=88; }',
               'ash_target':'if step==1 && !ok { out_ret=2; }',
               'ash_status':'if step==2 && ok { out_ret=0; }'}
    bindings=(abi/'shell.rs').read_text()
    for name,edit in (edits | jvm_edits).items():
        start=bindings.index('pub fn '+name+'(')
        end=bindings.index('\n}',start)
        mark=bindings.index('LaserError::from_status(st)?;',start,end)+len('LaserError::from_status(st)?;')
        bindings=bindings[:mark]+f'\n    if super::injected("{name}") {{ {edit} }}'+bindings[mark:]
    bindings+='''
fn injected(binding:&str)->bool {
    static SELECT:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    SELECT.get_or_init(||std::env::args().nth(1).unwrap_or_default())==binding
}
'''
    (abi/'witness.rs').write_text(bindings)
    run('rustc','--edition=2021','--cfg','test','-O','-Coverflow-checks=yes','oracle/stream.rs',
        '-L',work,'-lstatic=ash','-o',work/'stream')
    counts=json.loads(run(work/'stream'))
    assert sum(counts)==1_000_000 and counts[12]>0
    refused=[]
    for name in edits:
        result=subprocess.run([work/'stream',name],capture_output=True,text=True,timeout=60)
        assert result.returncode==101 and 'step=' in result.stderr,(name,result.stderr[:512])
        refused.append(name)
    run('rustc','--edition=2021','-O','-Coverflow-checks=yes','oracle/jvm.rs',
        '-L',work,'-lstatic=ash','-o',work/'jvm')
    cases=json.loads(run(work/'jvm'))
    assert cases==[1_000_000]*3
    substitutions=[('ash_view_reason',0),('ash_view_reason',1),('ash_view_step',1),
                    ('ash_target',2),('ash_status',2)]
    for name,op in substitutions:
        result=subprocess.run([work/'jvm',name,str(op)],capture_output=True,text=True,timeout=60)
        caller=['changed','insets','status'][op]
        assert result.returncode==101 and f'op={op} ' in result.stderr,(name,caller,result.stderr[:512])
        refused.append(caller+'.'+name)
    controls=jni_substitutions(src,work,run,substitutions)
    return dict(stock_substitutions=controls,jni_completions=dict(zip(['changed','insets','status'],cases)),input_operations=sum(counts),drains=counts[12],refused=refused)
