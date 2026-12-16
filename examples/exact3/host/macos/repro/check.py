"""Reproduce current provider boundaries separately from passing port cases."""
from pathlib import Path
import csv, sys, re, os, json, tempfile, subprocess
sys.path.insert(0,'oracle')
from test_report import completed
from vendor import policy, bytecode_dependencies, verify_dependencies
verify_dependencies()
paths=sorted(Path('repro').glob('*.lsrk'))
rows=list(csv.DictReader(open('coverage.csv')))
assert {p.stem for p in paths}=={Path(r['rust_path']).stem for r in rows if r['status']=='partial'}
code=policy()+bytecode_dependencies()+'\n'.join(Path(p).read_text() for p in Path('order').read_text().split())
code+='\n'+Path('vendor/js/ts-build/define.lsrk').read_text()
cli=Path('vendor/contract/cli')
code+='\n'+(cli/'shared.lsrk').read_text()
code+=next(line for line in (cli/'session/observe.lsrk').read_text().splitlines() if line.startswith('const CLI_SESSION_NONE:'))+'\n'
code+=(cli/'session/callbacks.lsrk').read_text().split('pub fn cli_compile_session_compile_path_ported(')[0]
code=re.sub(r'^from .* import .*$', '', code, flags=re.M)
code=re.sub(r'^(  )+',lambda m:'\t'*(len(m[0])//2),code,flags=re.M)
with tempfile.TemporaryDirectory() as work:
    program=Path(work)/'boundaries.lsrk'
    program.write_text(code+'\n'+'\n'.join(p.read_text() for p in paths))
    env=os.environ.copy()
    if 'MAC_TEST_SDK' in env:env['SDKROOT']=env['MAC_TEST_SDK']
    proc=subprocess.run([env['LASER'],'test',program,'--json'],env=env,text=True,stdout=subprocess.PIPE)
    print(proc.stdout.rstrip())
    proc.check_returncode()
    assert completed(json.loads(proc.stdout),program)['passed']==len(paths)
for file,provider,name in [('admit','engine/core-link','emit_appkit'),('calls','js/ts-build','build_with_hoisted_packages'),
        ('build','contract/cli','compile_path_ported_for_target'),('select','apple/tool','captured_inputs_for_plan')]:
    root=Path('../..')/provider
    exports=[]
    for f in root.rglob('*.lsrk'):
        if 'vendor' in f.parts or 'oracle' in f.parts:continue
        exports.extend(re.findall(r'^pub fn (\w+)\(',f.read_text(),re.M))
    print(file,provider,name,'matching public functions',sorted(e for e in exports if name in e))
