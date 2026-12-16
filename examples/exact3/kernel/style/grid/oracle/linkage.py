"""Assemble the grid slice using the lead's published module definitions."""
import csv,os,sys,runpy
from pathlib import Path
root=Path(__file__).resolve().parents[2]

def build(full,tests):
    # The production join itself is independent of the lead's coverage ledger.
    previous=Path.cwd()
    args=sys.argv
    try:
        os.chdir(root)
        sys.argv=['grid','build']
        import check as c,groups
        from focus import focus,decl
        paths={r['group']:[str(p.with_suffix('')) for p in groups.group_paths(Path(r['group']))]
               for r in csv.DictReader(open('GROUPS.tsv'),delimiter='\t')}
        body=c.production([f for files in paths.values() for f in files])
        local=c.source(paths['grid']+(paths['calc'] if full else []))
        names=' '.join(m[1] for m in decl.finditer(local))
        marker='\n// Grid exports.\n'
        part=focus(body+marker,marker,names+' '+tests)
        c.declared(part)
        return part
    finally:
        sys.argv=args
        os.chdir(previous)
