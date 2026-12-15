from pathlib import Path
import os,re,sys
root=Path(__file__).resolve().parents[1]

def joined(tests=False):
    files=[root/p for p in (root/'order').read_text().splitlines()]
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
