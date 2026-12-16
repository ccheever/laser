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
    publisher=tree/package/'src/publisher.rs'
    parent=publisher.read_text()
    retain='queue.parts.push(bad);' if label=='stock' else 'queue.retain(&bad).unwrap();'
    # Isolate the actual fold from the optional debug-only sequential
    # precheck. In a checked build the latter already returns Snapshot's
    # own error, which is exercised separately by queue.each below.
    fold='''let mut fold=Folded::default();
        fold.fold(&clean).unwrap();
        fold.fold(&bad).unwrap_err()''' if label=='stock' else '''let mut staged=Behind::default();
        staged.retain(&clean).unwrap();
        staged.retain(&bad).unwrap();
        assert_eq!(staged.queue.pending(0).unwrap(),2);
        assert_eq!(staged.queue.prepare(0,Table::Node as u32,Table::Entry as u32).unwrap(),0);
        malformed()'''
    malformed=P('oracle/malformed.rs').read_text().replace('RETAIN_BAD',retain).replace('FOLD_BAD',fold)
    bad=probe/(label+'.bad')
    bad.unlink(missing_ok=True)
    output=probe/(label+'.txt')
    calls=probe/(label+'.calls')
    for item in [output,calls]: item.unlink(missing_ok=True)
    env=dict(os.environ,CE_BAD=str(bad),CE_COMMANDS=str(output),CE_CALLS=str(calls))
    print(label,flush=True)
    try:
        write(publisher,parent+malformed)
        write(lib,original+'\n#[cfg(test)] mod publish_commands;\n')
        with (probe/(label+'.log')).open('w') as log:
            subprocess.run(['cargo','test','--offline','--locked','-p','exact-core-engine','--lib',
                            '--','--exact',case,'publisher::deferred_private_revision'],cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT,check=True)
    finally:
        write(lib,original)
        write(publisher,parent)
    observed={line.split('\t')[1] for line in calls.read_text().splitlines()
              if line.startswith(case+'\t')} if calls.exists() else set()
    return output.read_text().splitlines(),observed,bad.read_text().splitlines()

stock,none,stock_bad=histories('stock')
assert stock and not none
install(rust,tree,abi)
adapted,observed,adapted_bad=histories('adapted')
assert len(stock_bad)==8 and stock_bad==adapted_bad,(stock_bad,adapted_bad)
assert adapted==stock,(stock,adapted)
required={'view_'+name for name in ['add','resolve','available','freeze','matches','take']}
assert required<=observed,required-observed
facts=dict(sha256=hashlib.sha256(source.encode()).hexdigest(),compiler=run(laser,'--version').strip(),
           rustc=run('rustc','--version').strip(),exact3=os.environ['EXACT3_PIN'],
           matched=stock,malformed=stock_bad,observed=sorted(observed))
(work/'commands.json').write_text(json.dumps(facts,indent=2)+'\n')
print(stock)
