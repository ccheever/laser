"""Both signed-zero policies are tested. Stock selects the host oracle."""
from pathlib import Path
import platform
import shutil


def select(c):
    dest = c.work/'storage_reference'
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree('oracle',dest)
    c.oracle = dest
    base=(dest/'vectors.txt').read_text()
    second=base
    for line in Path('storage/oracle/second.txt').read_text().splitlines():
        group,old,new=line.split()
        assert group=='basis' and old[:-8]==new[:-8] and second.count(old)==1
        second=second.replace(old,new)
    policy=platform.machine().lower() in ('x86_64','amd64')
    exe=c.work/'zero_probe'
    c.run('rustc','--edition=2021','-O','storage/oracle/zero_probe.rs','-o',exe)
    answers=[int(x) for x in c.run(exe).split()]
    want=[]
    for x in (0,1<<31):
        for y in (0,1<<31):
            want.extend((y,y) if policy else (x|y,x&y))
    assert answers==want,(platform.machine(),answers,want)
    c.stage['zero_pairs_min_max']=answers
    c.stage['zero_tie_second_operand']=policy
    (dest/'vectors.txt').write_text(second if policy else base)
    # Keep the original portable test as well, including its mutations.
    test=Path('oracle/basis.lsrk').read_text()
    def cases(text):
        return ''.join('\\x%02x'%x for line in text.splitlines() if line.startswith('basis ')
                       for x in bytes.fromhex(line.split()[1]))
    checks=test.replace('KS_BASIS','KS_PORTABLE')
    checks+=f'\nconst KS_PORTABLE: Slice[u8]=b"{cases(base)}"\n'
    checks+=f'const KS_SECOND: Slice[u8]=b"{cases(second)}"\n'
    for name,value in [('SECOND','true'),('PORTABLE','false'),('BASIS',str(policy).lower())]:
        clone=test.split('\n@export_abi',1)[0].replace('test_ks_basis','test_ks_target_'+name)
        clone=clone.replace('KS_BASIS','KS_'+name).replace('ks_viewport_unit_basis(', 'ks_storage_basis(')
        checks+=clone.replace('sh: data.read_u32_le(p+28))','sh: data.read_u32_le(p+28), second: '+value+')')+'\n'
    (dest/'basis.lsrk').write_text(checks)
    # Add the auditor's parser faults to the normal replay. The lead's
    # table and the oracle's Rust results stay unchanged.
    with (dest/'mutations.tsv').open('a') as out:
        out.write(Path('storage/oracle/audit.tsv').read_text())
