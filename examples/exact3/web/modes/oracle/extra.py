from integrate import install,suite,work,src,tree,root
import shutil
def probes():
    install(True)
    shutil.copy('oracle/probes.rs',src)
    with (src/'observe.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="probes.rs"] mod probes;\n')
    assert suite('probes',['--lib','observe::probes','--','--nocapture'])==0
    return '\n'.join(sorted(set(s.split('\t',1)[1] for s in (work/'probes/trace').read_text().splitlines())))+'\n'
if __name__=='__main__':
    from pathlib import Path
    result=probes()
    (work/'probes.tsv').write_text(result)
    Path('oracle/probes.tsv').write_text(result)
