from group_runner import run,oracle,work,evidence

def compare(samples):
    preamble=(work/'recovery.rs').read_text().split('fn observe(')[0]
    (work/'identity.rs').write_text(preamble+(oracle/'identity.rs').read_text())
    args=(work/'recovery.args').read_text().splitlines()
    (work/'identity.args').write_text('\n'.join('identity.rs' if x=='recovery.rs' else
                                      'identity' if x=='recovery' else x for x in args)+'\n')
    run(2,'identity_build',['rustc','@identity.args'])
    raw=run(2,'identity',['./identity',str(samples)])
    assert raw.strip()==f'{samples} joins'
    evidence['rungs']['2'][-1].update(comparisons=samples,seed=421)
