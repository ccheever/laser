"""Run only after replay. Relink the generated oracle with the mutated archive."""
from pathlib import Path
import os,subprocess,sys
import audit

module=sys.argv[2]
work=Path(os.environ['CLI_PACKAGE_WORK'])
local=Path.cwd()
def replay():
    if module!='permissions':
        return audit.copy()
    # The tiny fixed graphs terminate in far fewer than 65536 visits.
    # Check that property deterministically, even for an edit that
    # loops forever on a single missing edge or an empty name stack.
    # Only the Wasm replay is metered. Rejoin the original mutant for
    # the native comparison, with no bound on its generated cases.
    file=Path('permissions.lsrk')
    source=file.read_text()
    loop=next(line for line in source.splitlines() if line.startswith('\t\twhile '))
    metered='\t\tvar visits: u32=0\n'+loop+"""
			visits+=1
			if visits>65536:
				d[3]=3
				return CLI_M_NONE"""
    file.write_text(source.replace(loop,metered))
    try:
        audit.copy()
    finally:
        file.write_text(Path('prelude').read_text()+Path('store.lsrk').read_text()+'\n'+source)

if sys.argv[1]=='fast':
    try:
        replay()
    except subprocess.TimeoutExpired:
        # A slow replay earns no refusal credit. Hand it to the native stage.
        Path('slow_replay').touch()
    else:
        Path('replayed').touch()
    raise SystemExit(0)

log=Path(os.environ['CLI_PACKAGE_RESULTS'])/local.name
log.mkdir()
def stage(name,command,cwd=local):
    result=subprocess.run(command,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (log/name).write_bytes(result.stdout)
    if result.returncode:
        # Keep a compile or link failure distinct from an oracle mismatch.
        (log/'failed').write_text(name)
        raise SystemExit(1)
    return result.stdout.decode()

# --run is also invoked on the unchanged tree and on a fast-stage timeout.
if not Path('replayed').is_file() and not Path('slow_replay').is_file():
    replay()

stage('build',[os.environ['LASER'],'build',module+'.lsrk','--release','--lean',
               '--symbol-prefix','cli_packages_'+module+'_','--static-lib','lib'+module+'.a'])
def relink(args,name):
    cmd=(work/args).read_text().splitlines()
    cmd[cmd.index('-o')+1]=str(local/name)
    # Search the private directory first. Never overwrite the stock libraries.
    cmd.insert(0,'-Lnative='+str(local))
    stage('link_'+name,['rustc',*cmd],work)

if module=='json_types':
    relink('args','answers')
    assert stage('predicates',['./answers','generate']).strip()=='100000'
if module in ('json_types','permissions'):
    deps=[arg for arg in (work/'args').read_text().splitlines()
          if arg.startswith(('serde_json=','dependency='))]
    flags=[opt for arg in deps for opt in ('--extern' if arg.startswith('serde_json=') else '-L',arg)]
    stage('link_grammar',['rustc','--edition=2024','-O','--cfg',module,work/'faults.rs',
                          '-Lnative=.','-lstatic='+module,*flags,'-o','grammar'])
    total=stage('grammar',['./grammar',work/'package.seeds']).strip()
else:
    relink('stress.args','generate')
    total=stage('grammar',['./generate','1000000']).splitlines()[1]
assert total=='1000000'
(log/'complete').write_text(total)
