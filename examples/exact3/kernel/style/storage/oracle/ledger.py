"""Use the single storage ledger selected by the lead's oracle/groups.py."""
import csv
from pathlib import Path
from footprint import digest


def collect(c,here,report):
    with open('GROUPS.tsv') as groups:
        group,=[r for r in csv.DictReader(groups,delimiter='\t') if r['group']=='storage']
    assigned=group['paths'].split(',')
    tables=[Path('coverage.csv'), *sorted(Path('.').glob('*/coverage.csv'))]
    rows={}
    for table in tables:
        with table.open() as stream:
            for row in csv.DictReader(stream):
                name=row['rust_path']
                if name not in assigned:
                    continue
                assert name not in rows,('duplicate coverage',name,table)
                assert all((table.parent/k).exists() for k in row['k_paths'].split())
                assert row['rung']=='3'
                if row['kind']=='test':
                    assert row['status']=='replayed'
                # The lead counts the empty string after the final newline.
                # Apply the brief's wc -l convention to the group report.
                lines=(c.rust/name).read_bytes().count(b'\n')
                assert int(row['rust_lines']) in (lines,lines+1)
                bucket=report.setdefault('coverage',{}).setdefault(row['status'],dict(files=0,lines=0))
                bucket['files']+=1
                bucket['lines']+=lines
                rows[name]=str(table)
    assert sorted(rows)==sorted(assigned) and len(rows)==12
    report['coverage_sources']=rows
    report['coverage_sha256']=digest(Path('coverage.csv'))

    # The parent sweep covers the generator, diagnostics and parser files.
    # Preserve its original results separately from fresh group sweeps.
    with open('oracle/sweeps.tsv') as stream:
        sweeps={row['file']:row for row in csv.DictReader(stream,delimiter='\t')}
    covered=set()
    with Path('coverage.csv').open() as stream:
        for row in csv.DictReader(stream):
            if row['rust_path'] in rows and row['status']=='complete':
                covered.update(k for k in row['k_paths'].split() if k.endswith('.lsrk'))
    assert covered and covered<=sweeps.keys()
    report['setup']['parent_inventory']={k:dict(sha256=digest(Path(k)),record=sweeps[k])
                                          for k in sorted(covered)}
    report['setup']['group_inventory']=digest(here/'oracle/sweeps.tsv')
    # Dynamic, typed codec examples and the raw schema entry must both
    # depend on K. Keep the two paths distinct in the evidence.
    calls=report['rung3']['skipped_calls']
    required='ks_build_schema ks_schema_default ks_codec_emit ks_emit_storage ks_write_validate_domain ks_error_debug ks_error_format ks_error_equal ks_position_try_fallbacks_parse ks_aspect_ratio_parse ks_storage_basis ks_viewport_parse'
    assert set(required.split())<=calls.keys()
