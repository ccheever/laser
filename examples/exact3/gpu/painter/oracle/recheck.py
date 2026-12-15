"""Reapply kmutate survivors to the new focused tests without editing a checkout."""
import csv, re, sys
from pathlib import Path
import boundaries, mutations

def check(name, table):
    rows=list(csv.DictReader(table.open(),delimiter='\t'))
    targets=[r for r in rows if r['result']=='SURVIVED']
    if not targets:
        return
    original=Path(name+'.lsrk').read_text()
    raw=original.splitlines(keepends=True)
    read=mutations.read
    def trial(modified):
        def substitute(*names):
            return ''.join((modified+'\n') if n==name else read(n) for n in names)
        mutations.read=substitute
        # The joined engine and driver libraries use their own read_text.
        # Replace the same declaration block there as well.
        try:
            src=boundaries.library(name).replace(original,modified)+boundaries.extra(name)
            return mutations.native(*mutations.focus(src))
        finally:
            mutations.read=read
    if not trial(original): raise RuntimeError('failed control '+name)
    for r in targets:
        line=int(r['line'])-1
        source=raw[line]
        assert source.strip()==r['source'],(name,line+1,source,r['source'])
        was,now=r['was'],r['became']
        if now=='(removed)': now=''
        matches=list(re.finditer(re.escape(was),source))
        assert matches
        for match in matches:
            changed=raw.copy()
            changed[line]=source[:match.start()]+now+source[match.end():]
            try:
                status='survived' if trial(''.join(changed)) else 'refused'
            except SystemExit as exc:
                status='build-error'
                print(str(exc)[:200],file=sys.stderr)
            print(name,line+1,match.start(),was,now,status,sep='\t',flush=True)

if __name__=='__main__':
    for name in sys.argv[2:]:
        check(name,Path(sys.argv[1])/(name+'.tsv'))
