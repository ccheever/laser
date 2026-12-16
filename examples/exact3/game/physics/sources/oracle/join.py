"""Join shared private records and the transitive declarations used from vendor."""
from pathlib import Path
import re, subprocess

def right_tie():
    arch=subprocess.check_output(['clang','-dumpmachine'],text=True).strip().split('-')[0]
    if arch in ('x86_64','amd64'): return True
    if arch in ('arm64','aarch64'): return False
    raise ValueError(f'Unverified Rust zero tie for {arch}')

def joined(right=None):
    if right is None: right=right_tie()
    policy='const GM_RIGHT_TIE: bool='+str(right).lower()
    own='\n'.join(p.read_text() for p in [Path('types.lsrk'),*sorted(p for p in Path('.').glob('*.lsrk') if p.name not in ('types.lsrk','rows.lsrk'))])
    # Shared numeric rows keep their defining module in native, Pilot and Wasm.
    imports=re.findall(r'^from "rows.lsrk" import .+$',own,re.M)
    own=re.sub(r'^from "rows.lsrk" import .+$','',own,flags=re.M)
    symbols={}
    for p in sorted(Path('vendor').rglob('*.lsrk')):
        for match in re.finditer(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:record|sum|fn|const) (\w+)[^\n]*(?:\n\t[^\n]*)*',p.read_text()):
            name=match[1]
            assert name not in symbols, name
            symbols[name]=match[0].removeprefix('@export_abi\n')
    result={}
    def add(s):
        for key in re.findall(r'\b\w+\b',s):
            if key in symbols and key not in result:
                result[key]=symbols[key]
                add(symbols[key])
    add(own)
    return '\n\n'.join([*imports,policy,*result.values(),own])+'\n'
if __name__=='__main__': print(joined())
