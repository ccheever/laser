import os
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
lead = root.parent / 'oracle/adapter'
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'driver'
tree = work / 'tree'
src = tree / 'contract/cli/src'
rust = Path(os.environ['RUST_TREE']).resolve()
command = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast',
           '-p', 'contract', '-p', 'exact-agent-mcp', '--', '--test-threads=2']


profile_command=['cargo','test','--offline','--locked','-p','contract','--test','compile_cost',
                 '--','--ignored','--exact','profile_duo']


def install():
    import hashlib
    bindings=work/'abi/driver.rs'
    lib=work/'libcli_k.rlib'
    subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',bindings,
                    '-L','native='+str(work),'-l','static=driver','-o',lib],check=True,cwd=work)
    digest=hashlib.sha256(lib.read_bytes()).hexdigest()
    adapter=root/'oracle/adapter'
    for name in ['testing','steps','properties']:
        code=(adapter/(name+'.rs')).read_text()
        if name=='properties':
            original=(rust/'contract/cli/src/properties.rs').read_text()
            code+=original[original.index('#[cfg(test)]'):]
        (src/(name+'.rs')).write_text(code)
    code=(rust/'contract/cli/src/lib.rs').read_text()
    from overlay import overlay, frame, display
    code=display(frame(overlay(code),adapter,src),adapter,src)
    (src/'driver.rs').write_bytes((adapter/'compile.rs').read_bytes())
    start=code.index('pub fn warning_rank(')
    end=code.index('pub(crate) fn entry_parent(',start)
    code=code[:start]+(adapter/'warnings.rs').read_text()+code[end:]
    (src/'lib.rs').write_text(code+'\n// '+digest+'\n')
    os.environ.update(RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(lib),
                      CLI_WORK=str(work), RUSTC_WRAPPER=str(lead/'compiler.py'))


def suite(mode):
    if mode == 'stock':
        subprocess.run([sys.executable, lead/'integrate.py', 'stock', 'driver'], cwd=work, check=True)
        for module in ['testing', 'properties']:
            (src / (module+'.rs')).touch()
    else:
        install()
    fixtures = work.parent.parent/'driver-fixtures'
    fixtures.mkdir(exist_ok=True)
    os.environ.update(TMPDIR=str(fixtures), CARGO_TARGET_DIR=str(tree/'target'), CARGO_PROFILE_TEST_DEBUG='0')
    with (work/(mode+'.log')).open('wb') as log:
        status=subprocess.call(command, cwd=tree, stdout=log, stderr=subprocess.STDOUT)
    with (work/(mode+'-profile.log')).open('wb') as log:
        profile=subprocess.call(profile_command,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
        (work/(mode+'-profile.exit')).write_text(str(profile))
    return status


if __name__ == '__main__':
    sys.exit(suite(sys.argv[1]))
