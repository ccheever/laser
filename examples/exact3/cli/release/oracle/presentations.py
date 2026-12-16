"""Link the admission owner's Rust loan adapters to the macOS build refusal."""
import sys


def projection(oracle):
    owner = oracle.parents[1] / 'admission'
    adapters = owner / 'oracle/adapter'
    def part(name, start, stop=None):
        src=(adapters/(name+'.rs')).read_text()
        return src[src.index(start):src.index(stop) if stop else None]
    return '\n'.join([
        'use crate::{bridge::library as k, parse::Reader};',
        'mod cli_projection { extern crate alloc;',
        (owner/'vendor/bytecode/tables.rs').read_text(), '}',
        part('site_map','pub(super) fn site_id','#[derive(Clone)]'),
        part('paths','pub(super) fn rel_display'),
        part('context','fn word(', 'pub(super) fn push_admission_missing'),
        part('admit','pub(super) fn host_finding','fn host_style('),
    ])


def install(oracle,target):
    # Leave check.rs and its check_admit module untouched in this overlay.
    # The lead's joint installation already supplies the shared implementation.
    text=target.read_text()
    original=(target.parent/'check_admit.rs').read_text()
    head=original[original.index('use exact_core_plan::'):original.index('pub(super) type Sites')]
    src='#[allow(unused_imports)]\nmod admit {\n'+head+projection(oracle)+'\n}'
    marker='use super::check_admit as admit;'
    assert text.count(marker)==1
    target.write_text(text.replace(marker,src))


def compare(run,oracle,w):
    owner=oracle.parents[1]/'admission/oracle'
    sys.path.append(str(owner))
    from contexts import fixtures
    fixtures(run,w)
    src=run.tree/'cli/src/ops'
    stock=(src/'check_admit.rs').read_text()
    (w/'original_admit.rs').write_text(stock)
    (w/'projected_admit.rs').write_text(stock[:stock.index('pub(super) type Sites')]+projection(oracle))
    body=(src/'release.rs').read_text()
    method=body[body.index('fn check_source_fix('):body.index('fn source_finding(')]
    method+=body[body.index('fn macos_build_refusal('):body.index('fn build_macos(')]
    (w/'presentation_body.rs').write_text(method)
    inputs=(owner/'probe_context.rs').read_text()
    keys=inputs[inputs.index('    let keys:'):inputs.index('    let missing =')]
    keys=keys[:keys.index('    if case == "commands"')]+keys[keys.index('    let mut all ='):]
    driver=(oracle/'presentation_cases.rs').read_text().replace('// INSERT SITE CASES',keys)
    (w/'presentation_cases.rs').write_text(driver)
    run.link(w/'presentation_cases.rs','presentation_cases','-L','.','-lstatic=manual')
    rows=run.run(w/'presentation_cases').splitlines()
    assert len(rows)==5
    counts=[tuple(map(int,r.split())) for r in rows]
    run.report['macos_refusals']=dict(plans=len(rows),refusals=sum(c for c,n in counts),
        ranged=sum(n for c,n in counts))
    assert all(c>0 and n>0 for c,n in counts)
    print('Presentation failures',run.report['macos_refusals'],flush=True)
