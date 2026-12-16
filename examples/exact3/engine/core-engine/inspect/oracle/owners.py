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
    text+='mod walk {\n'+P('oracle/walk.rs').read_text()+'impl Engine {\n'
    text+=part('    fn mounts<const','    /// For each plan node')+P('oracle/adapter/mounts.rs').read_text()+'}}\n'
    from adapter.shell import loans
    style=(rust/'engine/core-engine/src/style_snapshot/mod.rs').read_text()
    start=style.index("    pub fn node_tokens(")
    loan_start=len(text)
    text+="mod style_snapshot {\n"+P("oracle/style-loans.rs").read_text()
    text+="impl DevStyleSnapshot {"+loans+style[start:style.index("    /// Effective mode tuple",start)]+"}}\n"
    text+=P("oracle/adapter/tokens.rs").read_text()
    (work/'owners.rs').write_text(text+P('oracle/owners.rs').read_text())
    image=P('oracle/boundary.rs').read_text().split('fn main(){')[0]
    image+='#[allow(dead_code)] mod inspect_k {include!("abi/inspect.rs");}\n'
    image+='impl CoreEngine {fn adapted(&self,options:CanonicalCoreOptions)->CanonicalCore {\n'
    image+=P('oracle/adapter/canonical.rs').read_text()+'}}\n'+P('oracle/images.rs').read_text()
    (work/'images.rs').write_text(image)
    # The three real app fixtures have no authored token rows. Substitute
    # zero for a successful count on the generated nonempty snapshots.
    import subprocess
    adapter=text[loan_start:]
    key='let n=k::ce_inspect_tokens('
    pos=adapter.index('\n',adapter.index(key))
    mutant='#[allow(dead_code)] mod k {include!("abi/inspect.rs");}\n'
    mutant+=adapter[:pos]+' let n=n-n;'+adapter[pos:]+'fn main(){style_snapshot::sweep();}'
    (work/'empty_tokens.rs').write_text(mutant)
    run('rustc','--edition=2021','-O','empty_tokens.rs','-L','abi','-lstatic=inspect',cwd=work)
    negative=subprocess.run([work/'empty_tokens'],cwd=work,stderr=subprocess.PIPE,text=True)
    assert negative.returncode and 'token rows at' in negative.stderr,negative.stderr[-1000:]
    counts={'token_replacement_refused':True}
    for mode,flags in [('portable',[]),('native',['--cfg','exact_native'])]:
        run('rustc','--edition=2021','-O','-Cdebug-assertions=yes','owners.rs','-L','abi','-lstatic=inspect',*flags,cwd=work)
        counts[mode],counts[mode+'_walks'],counts[mode+'_token_and_turn_pairs']=map(int,run(work/'owners',cwd=work).split())
        assert counts[mode+'_token_and_turn_pairs']>=1000000
        assert counts[mode+'_walks']>=16000
        assert counts[mode]>=1000000
        run('rustc','--edition=2021','-O','images.rs','-L','abi','-lstatic=inspect',*flags,cwd=work)
        counts[mode+'_images']=int(run(work/'images',cwd=work))
        assert counts[mode+'_images']>=1000000
    # R9: the adapter returns K's bytes. Alter each K answer and require the
    # adapted image to change with it, and a call-K-return-Rust adapter to fail.
    import canary, large
    counts['altered_k_answers_followed']=canary.challenge(work,run)
    # R12: images at and past 2^32 bytes, against the unmodified Rust.
    counts['large_images']=large.large(work,run)
    counts['work_count_wrap']=large.wrap(work,run)
    return counts
