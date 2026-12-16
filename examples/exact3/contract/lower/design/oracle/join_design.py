from pathlib import Path
import sys, shutil, runpy, hashlib
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'oracle'))
import join

# Stage the lead's modules unchanged as siblings. The standalone root
# is design.lsrk, so its imported job module has a distinct file name.
modules={'occurrences':'shared/occurrences','expansion':'shared/expansion',
    'table':'vendor/base/table','design_state':'shared/design',
    'theme_store':'shared/theme','forma_types':'vendor/forma/types'}

def siblings():
    return [n+'.lsrk' for n in [*modules,'params','types']]

def fingerprints(work):
    return {n:hashlib.sha256((work/n).read_bytes()).hexdigest() for n in siblings()}

def build(work):
    for name,path in modules.items():
        shutil.copyfile(root.parent/(path+'.lsrk'),work/(name+'.lsrk'))
    params=runpy.run_path(str(root.parent/'params/oracle/join.py'))['library']()
    (work/'params.lsrk').write_text(join.import_records(params))
    shutil.copy(root.parent/'types.lsrk',work/'types.lsrk')
    body = '\n'.join(join.joined(root/p) for p in (root/'sources.txt').read_text().split())
    schema = root.parent/'vendor/kernel/style/vendor/kernel/schema'
    roles = '\n'.join(join.joined(schema/(p+'.lsrk')).expandtabs(2)
                      for p in ('types','rom','common','build/rows'))
    text = '\n'.join([roles, join.joined(root.parent/'types.lsrk'),
                      join.joined(root.parent/'foundation/bytes.lsrk'),
                      join.joined(root.parent/'vendor/forma/core/name.lsrk').expandtabs(2),
                      join.joined(root.parent/'vendor/kernel/style/words.lsrk').expandtabs(2),
                      join.joined(root.parent/'params/text.lsrk'), body])
    imports=[line for line in (root/'imports.txt').read_text().splitlines() if line.startswith('from ')]
    return '\n'.join(imports)+'\n'+join.import_records(text)
if __name__=='__main__':
    print(build(Path.cwd()))
