from pathlib import Path
import os
S=Path(os.environ['S'])
def join(names):
    return '\n'.join(Path(n+'.lsrk').read_text() for n in names.split())
def state():
    text=join('vendor/base/002/text').split('// Case data')[0]
    return text+join('types heap fold lib window paged')
if __name__=='__main__': (S/'state.lsrk').write_text(state())
