from pathlib import Path
import re, os

def project(path, names):
    # Link only the needed declarations from unchanged provider files.
    blocks = re.split(r'(?=^(?:pub )?(?:fn|const|record) )', Path(path).read_text(),flags=re.M)
    return ''.join(next(b for b in blocks if re.match(r'(?:pub )?(?:fn|const|record) '+name+r'\b',b)) for name in names.split()).replace('@export_abi\n','')

def join():
    parent=Path(os.environ.get('CP_TYPES','../types.lsrk'))
    return (parent.read_text()+
        project('vendor/core-eval/strings.lsrk','CE_BAD CE_SPACE')+
        project('vendor/core-eval/wire.lsrk','CE_WIDTH ce_instruction')+
        Path('scan.lsrk').read_text())
if __name__=='__main__': print(join())
