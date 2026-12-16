from pathlib import Path
import csv,io,re

def proof(output):
    matched=re.search(r'LEAN (\d+)/(\d+)',output)
    approved,total=map(int,matched.groups())
    return dict(approved=approved,residual=total-approved)

def audit_mutations(data):
    rows=[]
    for entry in data['results'].values():
        rows.extend(csv.DictReader(io.StringIO(entry['report']),delimiter='\t'))
    survivors=[r for r in rows if r['result']=='SURVIVED']
    with open('mutation-survivors.tsv') as f:
        equivalent={(r['file'],r['line']) for r in csv.DictReader(f,delimiter='\t')}
    assert {(r['file'],r['line']) for r in survivors}==equivalent
    assert all((r['was'],r['became'])==('>','>=') for r in survivors)
    assert rows and all(r['result'] in ('SURVIVED','refused') for r in rows)
    return dict(identity=data['identity'],command=data['command'],files=len(data['results']),
                refused=len(rows)-len(survivors),equivalent=len(survivors))

def wasm(run,laser,root,work,src,tests,count):
    body=tests.replace('pub fn test_origin_','@export_abi\npub fn test_origin_')
    (work/'allwasm.lsrk').write_text(src+body)
    output=run([laser,'build','allwasm.lsrk','--release','--lean','--target=wasm32','-o','all.wasm'])
    shutil_path=work/'wasm.js'
    shutil_path.write_bytes((root/'oracle/wasm.js').read_bytes())
    result=run(['node','wasm.js','all.wasm',count])
    # The scanner mutates conditions. Also change a string in the ROM-only file.
    asset='exact_session_resize'
    assert src.count(asset)>=1
    (work/'assetfault.lsrk').write_text(src.replace(asset,'exact_session_resizx',1)+body)
    run([laser,'build','assetfault.lsrk','--release','--lean','--target=wasm32','-o','fault.wasm'])
    rejected=run(['node','wasm.js','fault.wasm',count],refuse=True)
    assert 'Error: laser_test_origin_' in rejected,rejected
    return dict(lean=proof(output),passed=int(result.split()[0]),asset_refused=True)

def traces(data):
    expected={
        'library':{'at_admit_ios_collection','at_origin_account_message','at_origin_assets','at_origin_auth_link',
                   'at_origin_command','at_origin_compile','at_origin_directory','at_origin_entitle','at_origin_entitlement',
                   'at_origin_facts','at_origin_lacking','at_origin_message','at_origin_product_archive','at_origin_publish','at_origin_range',
                   'at_origin_record','at_origin_select','at_origin_select_in','at_origin_startup','at_origin_transport',
                   'at_origin_unsupported','at_origin_view_prefix','at_selected','at_selection_wire_origin','at_selection_wire_origin_registry','at_selection_field_policy','at_selection_field_handles','at_selection_field_submit','at_selection_field_completion','at_selection_app_drawers_requested','at_selection_alerts','at_selection_native','at_selection_separator_keys'},
        'accounts':{'at_selected','at_origin_select_in','at_origin_record','at_origin_unsupported','at_ledger_live_symbols'},
        'dependent':{'at_admit_ios_collection','at_origin_select','at_origin_range','at_origin_record','at_selection_wire_origin'},
    }
    assert len(data['suites'])==len(expected)
    removed=0
    for (name,required),suite in zip(expected.items(),data['suites']):
        calls=suite['calls']
        if name=='library' and not Path('/usr/bin/derq').exists():
            required.discard('at_origin_entitlement')
        missing=required-set(calls)
        assert not missing,(name,missing)
        assert suite['passed'] and not suite['failed'] and suite['exit']==0
        for fn in required:
            reduced={k:v for k,v in calls.items() if k!=fn}
            assert required-set(reduced)=={fn}
            removed+=1
    return dict(removed_trace_controls=removed,unobserved=data['unobserved'],claim=False)
