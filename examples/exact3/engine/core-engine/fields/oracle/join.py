from pathlib import Path
import re


def join(*files):
    def normalize(code):
        code = re.sub(r'^from .*\n', '', code, flags=re.M)
        return re.sub(r'^(  )+', lambda m: '\t'*(len(m[0])//2), code, flags=re.M)
    return ''.join(normalize(Path(f+'.lsrk').read_text())+'\n' for f in files)


base = 'vendor/base/004/'
sites = join(base+'digest',base+'text','sites')
