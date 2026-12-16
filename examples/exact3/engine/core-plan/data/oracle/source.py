from pathlib import Path
import re
import os

def implementation():
    text=Path('vendor/base/007/text.lsrk').read_text()
    prefix=text[text.index('pub fn base_scalar('):text.index('// Case data')]
    for path,names in [('store',['loc_lower','loc_alpha','loc_digit']),('url',['loc_escape_byte','loc_nibble'])]:
        src=Path('vendor/location',path+'.lsrk').read_text()
        for name in names:
            block,=re.findall(r'^fn '+name+r'\([^\n]*(?:\n +[^\n]*)*',src,re.M)
            prefix+=re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),block,flags=re.M)+'\n'
    shared=Path(os.environ.get('CP_DATA_SHARED','../shared'))
    prefix+=(shared/'run_types.lsrk').read_text()
    prefix+=re.sub(r'^from .*$', '',(shared/'run.lsrk').read_text(),flags=re.M)
    return prefix+'\n'.join(Path(f).read_text() for f in Path('join.txt').read_text().splitlines() if f!='owner.lsrk')

if __name__=='__main__':
    print(implementation())
