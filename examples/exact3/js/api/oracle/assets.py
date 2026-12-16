"""Refuse isolated edits against the full Rust catalogue in one Wasm build."""
phase = 'asset_checks'
rows = Path('oracle/assets.tsv').read_text().splitlines()
program, prefixes = clones(production, rows)
path = work / 'asset_change.lsrk'
path.write_text(program)
output = path.with_suffix('.wasm')
build_wasm(path, output)
inputs = work / 'ref/js/intl-pack'
field = 'full_assets' if short == 'jp' else 'comparisons'
total = e['wasm32'][field]
assert int(run('node','oracle/full.js',output,inputs)) == total
report = []
for row, prefix in zip(rows, prefixes):
    p = run('node','oracle/full.js',output,inputs,prefix,mutant=True,capture_error=True)
    # Build, loader, missing-export and setup errors are never witnesses.
    detail, = [s[7:] for s in p.splitlines() if s.startswith('Error: ')]
    if short=='jc':
        assert detail in Path('oracle/native.txt').read_text().splitlines(),detail
    else:
        step, length = map(int,detail.split())
        assert 0<=step<total
    report.append(dict(mutation=row,witness=detail))
    print("asset refused",row.split("\t")[0],flush=True)
e["rung2_assets"]=dict(refused=report)
