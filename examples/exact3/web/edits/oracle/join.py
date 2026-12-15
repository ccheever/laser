from pathlib import Path
import os,re,sys
root=Path(__file__).resolve().parents[1]

def joined(tests=False):
    files=[root/p for p in (root/'order').read_text().splitlines()]
    # The lead concatenates production files verbatim. Verify that each
    # tab-indented lexer unit is an exact transcription of the upstream
    # module, including every byte of its literals and data tables.
    for path in files:
        if path.name.startswith('cs_') and 'syntax' in path.parts:
            original=path.with_name(path.name[3:]).read_bytes()
            tabs=re.sub(rb'^(?:  )+',lambda m:b'\t'*(len(m[0])//2),original,flags=re.M)
            if path.read_bytes()!=tabs:
                raise ValueError('lexer transcription differs: '+path.name)
    first=next(i for i,p in enumerate(files) if p.parent==root)
    files.insert(first,Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')))
    if tests:
        files.extend(sorted((root/'oracle').glob('*.lsrk')))
    source=''.join(re.sub(r'^\t+',lambda m:'  '*len(m.group()),line)+'\n'
                   for file in files for line in file.read_text().splitlines()
                   if not line.startswith(('from "fields.lsrk" import ', 'from "types.lsrk" import ')))

    names=set()
    for name in re.findall(r'^(?:pub )?(?:fn|record|const|enum|struct) (\w+)',source,re.M):
        if name in names:
            raise ValueError('duplicate declaration '+name)
        names.add(name)
    return source

if __name__=='__main__':
    Path(sys.argv[1]).write_text(joined(len(sys.argv)>2))
