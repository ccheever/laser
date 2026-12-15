import os, platform
from pathlib import Path
import re, sys
root = Path(__file__).resolve().parents[1]
def joined(tests=False):
    files = [root/'vendor/base'/f'{p}.lsrk' for p in ('fields','text','radix','number')]
    files.append(root/'vendor/syntax/shared.lsrk')
    files.extend(root/'vendor/syntax/lex'/f'{p}.lsrk' for p in
                 'grammar_table text lib lex_raw literals rows cook lexer'.split())
    for folder,modules in [('num','records utf8 decimal writer lib digits text'),
                           ('color',('platform_x86_64' if platform.machine()=='x86_64' else 'platform')+' types named common syntax parse'),
                           ('plan','layout')]:
        files.extend(root/'vendor'/folder/f'{name}.lsrk' for name in modules.split())
    files.append(Path(os.environ.get('WEB_TYPES',root.parent/'types.lsrk')))
    files.extend(root/x for x in (root/'sources.txt').read_text().split())
    if tests:
        files.extend(sorted((root/'oracle').glob('*.lsrk')))
    return ''.join(re.sub(r'^\t+',lambda m:'  '*len(m.group()),line)+'\n'
                   for file in files for line in file.read_text().splitlines()
                   if not line.startswith(('from "fields.lsrk" import ', 'from "types.lsrk" import ')))
if __name__=='__main__':
    Path(sys.argv[1]).write_text(joined(len(sys.argv)>2))
