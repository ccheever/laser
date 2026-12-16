from pathlib import Path
import re,shutil,subprocess
from boundary import function

def native(work,rust,run,report):
    src=rust/'contract/cli/src'
    for p in [src/'symbols/elements.rs',Path('oracle/adapter/graph.rs'),Path('oracle/native.rs'),Path('oracle/generated.rs')]:
        shutil.copyfile(p,work/p.name)
    live=Path('oracle/adapter/live.rs').read_text().split('impl Graph')[0]
    exports=re.findall(r'@export_abi\s+pub fn cli_(\w+)',(work/'symbols.lsrk').read_text())
    writers=',\n'.join('("'+name+'",cli_k::cli_'+name+' as Writer)' for name in exports)
    (work/'probe.rs').write_text(live+'fn writers()->Vec<(&\'static str,Writer)>{vec!['+writers+']}\n')
    args=['rustc','@libs.args','-Awarnings','-L','native=.','-lstatic=symbols']
    run(2,[*args,'native.rs','-o','native'])
    count=int(run(2,['./native']))
    controls=0
    for name in exports:
        for fault in ('skip','replace'):
            proc=subprocess.run(['./native',name,fault],cwd=work,capture_output=True,text=True)
            assert proc.returncode==41 and proc.stderr.strip()=='response bypass: '+name
            controls+=1
    report['rungs']['2'].append(dict(command='./native ENTRY skip|replace',refused=controls))
    assert controls==2*len(exports)
    report.update(projection_calls=count,control_checks=controls,entry_points=exports)
    t=(src/'symbols.rs').read_text()
    p=(src/'symbols/partial.rs').read_text()
    ty=(src/'symbols/types.rs').read_text()
    ref='use elements::Element;\n'+t[t.index('struct Definition'):t.index('type Names')]
    ref+=t[t.index('type Shapes'):t.index('#[derive(Default)]')]
    ref+="""
#[derive(Default)]
struct Graph {
    raw:Vec<RawElement>,
    elements:Vec<Element>,
    definitions:Vec<Definition>,
    references:Vec<Reference>,
    shapes:Shapes,
    editor:bool,
}
impl Graph {
"""+function(t,'fn json(')+'}\n'
    ref+=function(t,'fn close(')+function(t,'fn write_symbol(')+function(t,'fn quote(')
    ref+='mod types { use super::*; use serde_json::json;\n'+function(ty,'pub(super) fn write(')+'}\n'
    ref+='type Aliases = BTreeMap<String,String>;\n'
    ref+=p[p.index('pub(super) struct Shadow'):p.index('impl Shadow')].replace('pub(super)','')
    ref+=function(p,'pub(super) fn shadows(').replace('pub(super)','')
    ref+=(work/'original.rs').read_text()
    adapter=Path('oracle/adapter/partial.rs').read_text()
    ref+=adapter[adapter.index('fn shadow_packet('):].replace('super::Pack','Pack')
    (work/'reference.rs').write_text(ref)
    run(2,[*args,'generated.rs','-o','generated'])
    n=int(run(2,['./generated']))
    assert n>=1000000
    report.update(generated_per_entry=n)
