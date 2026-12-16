"""Exercise the actual typed callback against the pinned pure Rust bodies."""
from pathlib import Path
import re, shutil

def function(path,name):
    text=path.read_text()
    start=text.index('fn '+name+'(')
    return 'pub(super) '+text[start:text.index('\n}',start)+2]+'\n'

def prepare(tree,oracle,w):
    stock=function(tree/'cli/src/ops/check_admit.rs','host_style')
    stock+=function(tree/'apple/tool/src/admit.rs','format_refusal_guidance')
    (w/'stock.rs').write_text(stock)
    keys=re.findall(r'\(\s*"([^"]+)",',stock)
    assert keys
    (w/'guide_keys').write_text('\n'.join(keys))
    client=function(oracle/'adapter/admit.rs','host_style')
    client+=function(oracle/'adapter/guidance.rs','platform_guidance')
    (w/'client.rs').write_text(client)
    shutil.copy(oracle/'seams.rs',w)
    shutil.copy(oracle/'source_ranges.rs',w)
    spans=function(tree/'contract/cli/src/edits.rs','span_byte_range').removeprefix('pub(super) ')
    diag=(tree/'diag/src/lib.rs').read_text()
    start=diag.index('    pub fn in_text(')
    (w/'spans.rs').write_text(spans+'impl Range {\n'+diag[start:diag.index('\n}',start)+2]+'\n')

def exercise(run,tree,oracle,w):
    prepare(tree,oracle,w)
    run('rustc','--edition=2021','-O','seams.rs','-L','.','-lstatic=manual')
    ranges,valid,calls,styles,hints,invalid=map(int,run(w/'seams').split())
    assert calls>=1000000 and all(0<n<calls for n in (styles,hints,invalid))
    assert ranges==calls and 0<valid<ranges
    return dict(ranges=ranges,valid=valid,pairs=calls,styles=styles,hints=hints,invalid_utf8=invalid)


def projected_maps(run,oracle,w):
    """Fast check without Cargo. Only ID newtypes are projected here."""
    from site_faults import controls
    enum=(run.tree/'engine/core-plan/src/admission_support.rs').read_text()
    enum=enum[enum.rindex('#[derive',0,enum.index('pub enum AdmissionSite')):]
    enum=enum[:enum.index('\n}')+2]
    ids=sorted(set(re.findall(r'exact_plan::(\w+)',enum)))
    types='mod exact_plan {\n'+''.join(
        '#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)] pub struct '+name+'(pub u32);\n'
        for name in ids)+'}\n'
    src=(oracle/'site_map_cases.rs').read_text()
    (w/'site_map_cases.rs').write_text(src.replace('use exact_core_plan::AdmissionSite;',types+enum))
    shutil.copy(oracle/'adapter/site_map.rs',w)

    class Probe:
        def link(self,source,binary,*args):
            run.run('rustc','--edition=2021','-O',source,*args,'-o',binary)
        def run(self,*args):
            return run.run(*args)

    probe=Probe()
    probe.report=run.report
    probe.link('site_map_cases.rs','site_map_cases','-L','.','-lstatic=manual')
    events,diffs=map(int,probe.run(w/'site_map_cases').split())
    assert events>=1000000 and diffs==0
    run.report['projected_site_events']=events
    controls(probe,oracle,w)
