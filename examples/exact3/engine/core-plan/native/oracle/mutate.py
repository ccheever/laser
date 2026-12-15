"""Small independent replay graphs for kmutate copies."""
from check import *
from vectors import policies,readers,fixtures
from join import dependencies
name=sys.argv[1]
body=source(['words','tables','targets','scroll'])
tests=source(['oracle/private'])
if name in ['presentation','nodes']:
    body=source(['words','tables'])
    tests=''
if name in ['presentation','nodes','tables']:
    body+=source(['presentation','nodes'])
    tests+=policies(literal,suite)[0]
if name in ['readers','admit','targets']:
    body+=source(['readers','admit'])
    tests+=readers(literal,suite)[0]
if name=='admit':
    body+=source(['presentation','nodes'])
    tests+=fixtures(literal,suite)[0]
schema=Path(env.get('CP_SCHEMA','../types.lsrk')).read_text()
(work/'fault.lsrk').write_text(schema+'\n'+dependencies(body)+body+tests)
p=subprocess.run([laser,'test','fault.lsrk'],cwd=work)
shutil.rmtree(work)
sys.exit(p.returncode)
