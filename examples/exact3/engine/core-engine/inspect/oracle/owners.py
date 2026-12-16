"""Compile the original private methods over small loans of their input types."""
from pathlib import Path as P

def owners(rust,work,run):
    source=(rust/'engine/core-engine/src/development/mod.rs').read_text()
    def part(a,b):
        at=source.index(a)
        return source[at:source.index(b,at)]
    methods=part('    pub(super) fn record_dev_detail','    pub(super) fn attach_write_sources')
    methods+=part('    pub(super) fn forget_dev_details','    pub(super) fn dev_sources')
    methods+=part('    pub(super) fn patch_dev_detail','    /// Borrow the open')
    methods+=part('    pub fn detail(', '    }')+'    }\n'
    methods+=part('    pub fn check_contract_revision(', '    /// Read and reset')
    text=part('/// One turn\'s detail', '/// A declaration')
    text+=part('fn intern_location(', '\n}')+'\n}\n'
    text+='mod reference {use super::*; impl Reference {\n'+methods+'}}\n'
    for name in ['ledger','paths']:
        text+=P('oracle/adapter',name+'.rs').read_text()
    (work/'owners.rs').write_text(text+P('oracle/owners.rs').read_text())
    counts={}
    for mode,flags in [('portable',[]),('native',['--cfg','exact_native'])]:
        run('rustc','--edition=2021','-O','owners.rs','-L','abi','-lstatic=inspect',*flags,cwd=work)
        counts[mode]=int(run(work/'owners',cwd=work))
        assert counts[mode]>=1000000
    return counts
