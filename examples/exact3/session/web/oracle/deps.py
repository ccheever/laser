from pathlib import Path
import re
def dependency_sources():
    files=list(Path('vendor/base').glob('*.lsrk'))+list(Path('vendor/host').glob('*.lsrk'))
    files+=list(Path('vendor/sources').glob('*.lsrk'))
    files+=list(Path('vendor/forma').rglob('*.lsrk'))
    files+=list(Path('vendor/shared').glob('*.lsrk'))
    files.append(Path('generated/roles.lsrk'))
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
    # The checker assembles one translation unit. Resolve explicit shared
    # imports against the byte-verified originals before removing their headers.
    for path,names in re.findall(r'^from "([^"]+)" import (.+)$',source,re.M):
        assert Path(path).parent==Path('vendor/shared')
        for name in names.split(', '):
            assert name in symbols and re.search(r'^pub (?:record|fn) '+name+r'\b',Path(path).read_text(),re.M),name
    source=re.sub(r'^from "vendor/shared/[^"]+" import .+$','',source,flags=re.M)
    needed=set()
    # The sourced graph is called by the Rust projection as well as K.
    pending=[source]+[name for name in symbols if name.startswith(('ses_sources_', 'ses_shift_'))]
    while pending:
        part=pending.pop()
        for name in re.findall(r'\b\w+\b',re.sub(r'//[^\n]*|b"(?:[^"\\]|\\.)*"','',part)):
            if name in symbols and name not in needed:
                needed.add(name)
                pending.append(symbols[name])
    return '\n\n'.join([symbols[k] for k in symbols if k in needed]+[source])

def verify_sources():
    for path in Path('vendor/shared').glob('*.lsrk'):
        assert path.read_bytes()==(Path('../shared')/path.name).read_bytes(),path
    for path in Path('vendor/forma').rglob('*.lsrk'):
        original=Path('../../forma')/path.relative_to('vendor/forma')
        assert path.read_bytes()==original.read_bytes(),path
    for path in Path('vendor/sources').rglob('*'):
        if not path.is_file(): continue
        relative=path.relative_to('vendor/sources')
        original=Path('../types.lsrk') if relative==Path('types.lsrk') else Path('../sources')/relative
        assert path.read_bytes()==original.read_bytes(),path

def inspect_join(code):
    # Undefined calls and unknown fields are rejected by the pinned Lean build.
    names=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner)\s+(\w+)',code,re.M)
    assert len(names)==len(set(names)),[n for n in names if names.count(n)>1]
    needles=re.findall(r'\.eq_at\([^,]+,\s*((?:[^()\n]|\([^()\n]*\))*)\)',code)
    large=0
    for body in re.split(r'(?m)^(?:pub )?fn ',code):
        n=sum(int(length)*int(width)//8 for width,length in
                re.findall(r'var \w+:\s*FixedArray\[[ufi](\d+),\s*(\d+)\]',body))
        large=max(n,large)
    return dict(declarations=len(names),duplicate_names=0,
                dynamic_needles=[n for n in needles if not n.startswith('b"')],
                f32_occurrences=len(re.findall(r'\bf32\b',code)),
                signed_wide_slices=code.count('Slice[i64]'),
                largest_local_array_sum_bytes=large)
