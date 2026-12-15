import os,re
from pathlib import Path as P
def join(files):
    text=''
    for name in files:
        path=P(name+'.lsrk')
        if name=='../types' and 'CE_TYPES' in os.environ:
            path=P(os.environ['CE_TYPES'])
        s=path.read_text()
        if name.startswith('vendor/location/'):
            s=re.sub('(?m)^(  )+',lambda m:'\t'*(len(m[0])//2),s)
        text+=re.sub('(?m)^from .*\n','',s)+'\n'
    return text
if __name__=='__main__':
    (P(os.environ['TMPDIR'])/'ce_native.lsrk').write_text(join(P('modules').read_text().split()))
