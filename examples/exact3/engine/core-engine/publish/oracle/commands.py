"""Compare delayed host drains using the pinned engine and the publication overlay."""
import hashlib, json, os, subprocess
from pathlib import Path as P
from adapter.install import install, tree_copy, package, modules, write
from run import source_code, work, rust, abi, laser, run

source=source_code()
assert source==(work/'publish.lsrk').read_text()
probe=work/'commands'
probe.mkdir(exist_ok=True)
tree=tree_copy(rust,probe)
lib=tree/package/'src/lib.rs'
write(lib.with_name('publish_commands.rs'),P('oracle/commands.rs').read_text())
for path in [P('Cargo.lock'),package/'Cargo.toml',*(package/f'src/{name}.rs' for name in modules)]:
    write(tree/path,(rust/path).read_text())

case='publish_commands::publication_commands'
def histories(label):
    original=lib.read_text()
    output=probe/(label+'.txt')
    calls=probe/(label+'.calls')
    for item in [output,calls]: item.unlink(missing_ok=True)
    env=dict(os.environ,CE_COMMANDS=str(output),CE_CALLS=str(calls))
    print(label,flush=True)
    try:
        write(lib,original+'\n#[cfg(test)] mod publish_commands;\n')
        with (probe/(label+'.log')).open('w') as log:
            subprocess.run(['cargo','test','--offline','--locked','-p','exact-core-engine','--lib',
                            '--','--exact',case],cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
    finally:
        write(lib,original)
    observed={line.split('\t')[1] for line in calls.read_text().splitlines()
              if line.startswith(case+'\t')} if calls.exists() else set()
    return output.read_text().splitlines(),observed

stock,none=histories('stock')
assert stock and not none
install(rust,tree,abi)
adapted,observed=histories('adapted')
assert adapted==stock,(stock,adapted)
required={'view_'+name for name in ['add','resolve','available','freeze','matches','take']}
assert required<=observed,required-observed
facts=dict(sha256=hashlib.sha256(source.encode()).hexdigest(),compiler=run(laser,'--version').strip(),
           rustc=run('rustc','--version').strip(),exact3=os.environ['EXACT3_PIN'],
           matched=stock,observed=sorted(observed))
P('commands.json').write_text(json.dumps(facts,indent=2)+'\n')
print(stock)
