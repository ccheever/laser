import csv, os, random, resource, statistics, subprocess, sys
from pathlib import Path
def stage_sections(work,root):
    # Compile copies only for the section timers. Keep the stock rlib for the
    # shipping baseline and check every timer against its complete return.
    src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
    gate='    plan.redecode()\n        .map_err(|e| format!("invalid plan: {e:?}"))?;'
    sections=[]
    for name,begin,end in [('rust','pub fn compile_path_for_rust','/// Crate providing'),
                            ('typescript','pub fn design_exports','fn tokens(')]:
        code=(src/(name+'.rs')).read_text()
        code=code[code.index('use exact_plan'):code.index(begin)]+code[code.index(end):]
        assert code.count(gate)==1
        code=code.replace(gate,'').replace('include_str!("../../../','include_str!(concat!(env!("RUST_TREE"),"/')
        for file in ('data/storage.d.ts','canvas/types.d.ts'):
            code=code.replace('/'+file+'")','/'+file+'"))')
        sections.append('mod '+name+'_section {\n'+code+'\n}')
    adapter=(root/'oracle/adapter/rust.rs').read_text()
    start=adapter.index('pub(crate) fn emit(')
    sections.append(adapter[start:adapter.index('/// Generate the default binding',start)])
    # Time the same forwarding code that runs in the unmodified test.
    # Stock compile_path_source_all is exactly compile_path_output.
    driver=(root/'oracle/adapter/driver.rs').read_text()
    sections.append("""mod snapshot {
use super::{cli_k,Plan};
use std::path::Path;
use contract::CompileError;
"""+driver[driver.index('fn id('):driver.index('fn loaded(')]+
        driver[driver.index('fn publish('):driver.index('pub(super) fn compile(')].replace('fn publish(', 'pub(super) fn publish(')+
        driver[driver.index('pub(crate) fn compile_source_all('):]+"\n}")
    # Both arms use the owner's real name allocator, field lookup and
    # enum layout. Benchmark the private functions with their exact imports.
    owner=(src/'symbols/types.rs').read_text()
    prefix=owner[owner.index('pub(super) type Aliases'):owner.index("impl Table for Checked")]
    stock=owner[owner.index("impl Table for Checked"):owner.index("impl<'a> Resolver")]
    adapter=(root/'oracle/adapter/typescript.rs').read_text()
    adapter=adapter[adapter.index('pub(crate) fn parameter'):].replace('crate::rust::view::','crate::view::')
    scopes='use contract_types::{Ty,Shapes}; use std::collections::BTreeMap;\n'
    call="""
pub(super) fn render(shapes:&Shapes, aliases:&Aliases, ty:&Ty) -> (String, Vec<Ty>) {
    let owner=Checked{shapes,aliases};
    let mut notes=Noted::default();
    let body=record(&owner,ty,&mut notes).unwrap();
    (body,notes.order)
}
"""
    sections.append('mod original_owner { use crate::typescript_section::{parameter, Table, Node, Noted, record};\n'+scopes+prefix+stock+call+'}')
    sections.append('mod typescript { use crate::cli_k;\n'+scopes+adapter+prefix+(root/'oracle/adapter/checked.rs').read_text()+call+'}')
    dest=work/'bench_extra.rs'
    dest.write_text('\n'.join(sections))
    os.environ['EMIT_BENCH_EXTRA']=str(dest)

def bench(work,root,rustc):
    stage_sections(work,root)
    os.environ['EMIT_BINDINGS']=str(work/'abi/emit.rs')
    rustc(root/'oracle/bench.rs','bench',['-Awarnings','-L','.','-lstatic=emit'])
    samples={}
    for case in ['rust','module','typescript','snapshot','owner','scale']:
        path=work/(case+'.csv')
        with path.open('w') as stream:
            job=subprocess.Popen(['./bench',case],cwd=work,stdout=stream)
            _,status,usage=os.wait4(job.pid,0)
            job.returncode=os.waitstatus_to_exitcode(status)
            if job.returncode: raise ValueError(case)
        print(case,path.read_text())
        data=list(csv.DictReader(path.open()))
        sizes = ['500','1000','2000','4000'] if case=='scale' else [None]
        for size in sizes:
            group = [row for row in data if row.get('shapes')==size]
            name = 'shapes_'+size if size else case
            samples[name]=summarize(group,usage)
    return samples

def summarize(data,usage):
    assert len(data)>10
    ratios=[int(r['k_integrated_ns'])/int(r['rust_ns']) for r in data]
    sections=[int(r['k_section_ns'])/int(r['rust_section_ns']) for r in data]
    rng=random.Random(191)
    meds=sorted(statistics.median(rng.choices(ratios,k=len(data))) for _ in range(5000))
    smeds=sorted(statistics.median(rng.choices(sections,k=len(data))) for _ in range(5000))
    result=dict(section_ratio=statistics.median(sections),section_bootstrap95=[smeds[125],smeds[4874]],
                median_ratio=statistics.median(ratios),bootstrap95=[meds[125],meds[4874]],
                peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024),
                pairs=data)
    print({k:v for k,v in result.items() if k!='pairs'})
    return result
