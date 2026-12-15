from pathlib import Path
src = Path(__file__).resolve().parent.parent
parts = (src/'sources.txt').read_text().split()
base = ['fields','text','checksum','radix','cursor'] + (src/'base.txt').read_text().split()
# The aggregate already injects these modules. Use the same snapshots.
vendors = ['plan/types','plan/semantics/paths','num/records','num/decimal',
           'num/writer','num/lib','num/digits','num/text']
shared = ['../vendor/base/'+x+'.lsrk' for x in base]
shared += ['../vendor/'+x+'.lsrk' for x in vendors]
shared += ['../types.lsrk','../foundation/bytes.lsrk']

def read(p):
    return ''.join(line.expandtabs(2) for line in (src/p).read_text().splitlines(True)
                   if not line.startswith('from '))

def check_base():
    import hashlib, sys
    snapshots=src.parents[2]/'base/snapshot'
    latest=max(p for p in snapshots.iterdir() if p.name.isdecimal()) if snapshots.is_dir() else None
    for entry in (src/'oracle/base.sha256').read_text().splitlines():
        digest,name=entry.split()
        data=(src.parent/'vendor/base'/name).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest,name
        if latest: assert data==(latest/name).read_bytes(),name
    print("Shared base checked against",latest.name if latest else "006 digests",file=sys.stderr)

def join(body=False):
    check_base()
    return '\n'.join(read(p) for p in (parts if body else shared+parts))

if __name__=='__main__':
    import sys
    print(join('--body' in sys.argv))
