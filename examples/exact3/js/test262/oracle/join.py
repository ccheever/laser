from pathlib import Path

def joined():
    files = [*sorted(Path('vendor/base').glob('*.lsrk')), *sorted(Path('.').glob('*.lsrk'))]
    return '\n'.join(line.expandtabs(2) for f in files for line in f.read_text().splitlines())+'\n'

if __name__=='__main__':
    print(joined())
