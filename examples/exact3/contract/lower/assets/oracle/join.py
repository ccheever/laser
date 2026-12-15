from pathlib import Path
src=Path(__file__).resolve().parent.parent
parts=['font_axes','bundled','sounds','images','color_profile']
deps=['vendor/plan/paths','vendor/base/004/digest']
shared=['../vendor/base/'+x for x in ('fields','text','checksum','radix','cursor')]+['../types']
def read(p):
    return ''.join(l.expandtabs(2) for l in (src/(p+'.lsrk')).read_text().splitlines(True) if not l.startswith('from '))
def join(body=False):
    return '\n'.join(read(p) for p in (parts if body else shared+deps+['../foundation/bytes']+parts))
if __name__=='__main__':
    import sys
    print(join('--body' in sys.argv))
