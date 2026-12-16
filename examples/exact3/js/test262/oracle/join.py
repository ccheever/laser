from pathlib import Path

def joined():
    files = [*sorted(Path('vendor').rglob('*.lsrk')), *sorted(Path('.').glob('*.lsrk'))]
    return '\n'.join(line.expandtabs(2) for f in files for line in f.read_text().splitlines() if line!='from "fields.lsrk" import base_Decimal, base_Width')+'\n'

if __name__=='__main__':
    print(joined())
