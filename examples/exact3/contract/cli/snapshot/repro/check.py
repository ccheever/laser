"""Report missing providers separately from the positive port checks.

The published names are real. Arguments are schematic loans or row IDs.
Stop when a definition appears so its owner can supply the actual signature.
"""
import os, re, subprocess
from pathlib import Path

here=Path(__file__).resolve().parent
cli=here.parents[1]
exact=here.parents[3]
groups={'cli_':cli,'cs_':exact/'contract/syntax','ks_':exact/'kernel/style'}
sources={prefix:set() for prefix in groups}
for prefix,root in groups.items():
    for path in root.rglob('*.lsrk'):
        if 'repro' in path.parts: continue
        sources[prefix].update(re.findall(r'^\s*(?:pub\s+)?fn\s+(\w+)\(',path.read_text(),re.M))
for path in sorted(here.glob('*.lsrk')):
    name=re.search(r'return (\w+)\(',path.read_text())[1]
    prefix=next(p for p in groups if name.startswith(p))
    interface=cli/'bake' if name=='cli_boot' else groups[prefix]
    assert '`'+name+'`' in (interface/'README.md').read_text(),name
    if name in sources[prefix]: raise SystemExit('Review new provider for '+name)
    result=subprocess.run([os.environ['LASER'],'check',path.name],cwd=here,
                          text=True,capture_output=True)
    output=result.stdout+result.stderr
    print(output,end='')
    assert result.returncode and 'unknown K function `'+name+'`' in output,path
