"""Install group projections against the parent's single cl_ffi library."""
from pathlib import Path

root=Path(__file__).resolve().parents[2]


def sources(lower):
    # The standalone sources installer also builds its own crate and runs
    # Cargo. Reuse its modules here with just the pinned type declarations.
    here=root/'sources/oracle/adapter'
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod graph;\nmod pack;\n')
    for module in sorted(here.glob('*.rs')):
        path=lower/module.name
        original=path.read_text() if path.exists() else ''
        body=module.read_text()
        if module.stem=='pack':
            body+=(here/'index.inc').read_text()
        if module.stem=='surface_signatures':
            body=original[original.index('/// A surface argument'):original.index('#[derive(Clone, Copy)]')]+body
        if module.stem=='fetches':
            imports=original[:original.index("/// Fetch's forbidden")]
            imports=imports.replace('SourceForm, ', '').replace('Bare, Number, Quoted','Bare, Quoted')
            imports=imports.replace('paging_query_collision, paging_query_param_ok, parse_field_pointer, ','')
            declarations=original[original.index('/// A declaration, checked'):original.index('/// The parameters')]
            signatures=original[original.index('type Signatures'):original.index('/// Where an action')]
            body=imports+declarations+signatures+body
        if '#[cfg(test)]' in original:
            body+='\n'+original[original.index('#[cfg(test)]'):]
        path.write_text(body)


def termination(lower):
    here=root/'term/oracle'
    path=lower/'termination.rs'
    original=path.read_text()
    public=original[original.index('pub const LIST_STEP_LIMIT'):original.index('impl SiteBound')]
    bridge=(here/'adapter/bridge.rs').read_text()
    assert bridge.count('use term_abi as k;')==bridge.count('// PUBLIC_DATA')==1
    bridge=bridge.replace('term_abi','cl_ffi').replace('// PUBLIC_DATA',public.replace(': Remedies,',': u8,'))
    harness=(here/'plans.rs').read_text()
    bridge+='\n#[cfg(test)]\n'+harness[harness.index('fn input('):harness.index('fn words(')]
    path.write_text(bridge)
    # Only the two original test modules and the projection are compiled.
    sub=lower/'termination'
    (sub/'coverage').mkdir(exist_ok=True)
    projection=(here/'adapter/plan.rs').read_text().split('#[cfg(oracle)]')[0]
    (sub/'projection.rs').write_text(projection)
