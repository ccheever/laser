from pathlib import Path
import re,os,subprocess,tempfile
shared='vendor/base/fields vendor/base/text vendor/base/number vendor/base/radix vendor/syntax/shared vendor/syntax/lex/text vendor/syntax/lex/lib vendor/syntax/lex/grammar_table'.split()
extra='vendor/types/algebra/support vendor/types/algebra/escape vendor/types/algebra/ids vendor/syntax/lex/debug_ranges vendor/syntax/lex/type_display'.split()
def source(root,adapter=False):
    parts=[]
    for name in (extra if adapter else shared+extra):
        path=root/(name+'.lsrk')
        owner=root.parent/path.relative_to(root/'vendor')
        if owner.exists():
            assert path.read_bytes()==owner.read_bytes(),name
        body=re.sub(r'(?m)^from .* import .*$', '',path.read_text().expandtabs(2))
        parts.append(body.replace('@export_abi\n',''))
    parts.append((root/'projection.lsrk').read_text().expandtabs(2))
    return '\n'+'\n'.join(parts)

def wasm(run,root,d,laser):
    (d/'projection.lsrk').write_text(source(root))
    run(2,laser,'build','projection.lsrk','--release','--lean','--target=wasm32',
        '--wasm-export','laser_cp_intern','--wasm-export','laser_cp_project','-o','projection.wasm',
        cwd=d,log='projection-build.log')
    result=run(2,'node',root/'oracle/projection.js',root/'oracle/projection.vec',cwd=d)
    assert result.strip()=='60 518',result

if __name__=='__main__':
    def invoke(_, *cmd, cwd, **opts):
        return subprocess.check_output(cmd,cwd=cwd,text=True)
    with tempfile.TemporaryDirectory() as work:
        wasm(invoke,Path.cwd(),Path(work),os.environ['LASER'])
