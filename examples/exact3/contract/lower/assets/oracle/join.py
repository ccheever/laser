from pathlib import Path
src = Path(__file__).resolve().parent.parent
parts = (src/'sources.txt').read_text().split()
# The aggregate already supplies the typed tables. Its builder currently
# selects only expression and binding roots. Include the hosted entries here.
bridges = (src/'builder.txt').read_text().split()
production = parts
parts = production + bridges
base = ['fields','text','checksum','radix','cursor'] + (src/'base.txt').read_text().split()
# The aggregate already injects these modules. Use the same snapshots.
vendors = ['plan/types','plan/semantics/paths','num/records','num/decimal',
           'num/writer','num/lib','num/digits','num/text']
shared = ['../vendor/base/'+x+'.lsrk' for x in base]
shared += ['../vendor/'+x+'.lsrk' for x in vendors]
shared += ['../types.lsrk','../foundation/bytes.lsrk','../shared/occurrences.lsrk',
           '../vendor/forma/types.lsrk','../shared/theme.lsrk',
           '../shared/font_store.lsrk','../vendor/contract/syntax/shared/document.lsrk',
           '../shared/syntax_index.lsrk']

def read(p):
    if p=='../row-imports':
        # The lead's stage_row_check roots, with base and foundation
        # supplied by this join. Pull the original design_rows functions.
        from plan import declarations
        rows=declarations('\n'.join(read('../design_rows/'+x+'.lsrk')
                                    for x in ('retention','query','services')))
        return '\n'.join(rows[k].replace('@export_abi\n','') for k in
                         ('cl_rows_expanded','cl_rows_judge','cl_rows_service'))
    if p=='../plan-imports':
        from plan import plan_sources
        return plan_sources(src,'\n'.join(read(x) for x in shared[:-1]),parts)
    body=''.join(line.expandtabs(2) for line in (src/p).read_text().splitlines(True)
                   if not line.startswith('from '))

    # The aggregate also internalizes services that borrow arenas.
    if p.endswith('/shared/document.lsrk'): return body.replace('pub fn cs_', 'fn cs_')
    if p.startswith('../shared/'): return body.replace('pub fn cl_', 'fn cl_')
    return body

shared.append('../shared/asset_windows.lsrk')
shared.extend(['../shared/asset_read.lsrk','../shared/asset_catalog.lsrk'])
shared.append('../row-imports')
shared.append('../shared/row_check.lsrk')
shared.append('../plan-imports')

def check_base():
    import hashlib, sys
    snapshots=src.parents[2]/'base/snapshot'
    latest=max(p for p in snapshots.iterdir() if p.name.isdecimal()) if snapshots.is_dir() else None
    checks=(src/'oracle/base.sha256').read_text().splitlines()
    assert sorted(line.split()[1] for line in checks)==sorted(x+'.lsrk' for x in base if '/' not in x)
    for entry in checks:
        digest,name=entry.split()
        data=(src.parent/'vendor/base'/name).read_bytes()
        assert hashlib.sha256(data).hexdigest()==digest,name
        if latest: assert data==(latest/name).read_bytes(),name
        print(name,"matches snapshot",latest.name if latest else "007 digest",file=sys.stderr)

def join(body=False):
    check_base()
    return '\n'.join(read(p) for p in (production if body else shared+parts))

if __name__=='__main__':
    import sys
    print(join('--body' in sys.argv))
