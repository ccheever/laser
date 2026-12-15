from pathlib import Path
import re
def dependency_sources():
    files=list(Path('vendor/base').glob('*.lsrk'))+list(Path('vendor/host').glob('*.lsrk'))
    symbols={}
    for f in sorted(files):
        parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|record|const|sum) )',f.read_text())
        for part in parts[1:]:
            name=re.match(r'(?:pub )?\w+ (\w+)',part)[1]
            assert name not in symbols,name
            symbols[name]=part.replace('@export_abi','').rstrip()
    return symbols

def join(source):
    symbols=dependency_sources()
    needed=set()
    pending=[source]
    while pending:
        part=pending.pop()
        for name in re.findall(r'\b\w+\b',re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',part)):
            if name in symbols and name not in needed:
                needed.add(name)
                pending.append(symbols[name])
    return '\n\n'.join([symbols[k] for k in symbols if k in needed]+[source])
