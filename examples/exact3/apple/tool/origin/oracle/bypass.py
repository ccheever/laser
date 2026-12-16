"""Fault-only overlay. No stock implementation is in either positive adapter."""
from pathlib import Path
import re,os,json,shutil,subprocess

# Method, Rust parameter aliases, expected K entry, original test filter.
control=[
 ('account_origin','record','','record','every_secret_the_app_keeps_is_granted_once'),
 ('account_origin','unsupported','','lacking','seeded_account_selection_ignoring_the_archive_is_refused'),
 ('account_origin','select_in','let has_ibex_carrier=ibc;','select_in','an_account_app_that_signs_in_selects_the_account_unit_with_its_record'),
 ('account_origin','selected','','at_selected','account_origin_refuses_client_id_newline_injection_and_bundled_ibc'),
 ('account_origin','transport','let transport=enabled;','transport','an_account_product_links_its_own_archive_in_place_of_the_sign_in_archive'),
 ('account_origin','link','','auth_link','an_account_product_links_its_own_archive_in_place_of_the_sign_in_archive'),
 ('account_origin','entitle','let identifier=id;','entitle','an_identifier_that_is_not_a_bundle_identifier_is_refused_before_the_entitlements'),
 ('origin','compile_for_build_in','','compile','a_collection_declaration_in_a_string_leaves_the_plan_ordinary'),
 ('origin','select_collection','','at_admit_ios_collection','another_origin_declaration_names_the_one_qualified_product'),
 ('origin','select','','select','an_origin_refusal_keeps_its_sentence_when_the_location_compile_fails'),
 ('origin','select_with_account','assert!(account.is_none());','select','a_resident_app_source_refuses_its_collection_before_publication'),
 ('origin','window_refusal','','message','an_origin_refusal_keeps_its_sentence_when_the_location_compile_fails'),
 ('origin','view_prefix','','view_prefix','an_account_product_links_its_own_archive_in_place_of_the_sign_in_archive'),
 ('origin','collection_declaration_range','','range','an_origin_refusal_prints_the_compilers_byte_column_after_a_bom'),
 ('origin_product','startup','let (header,swift,simulator)=(h,s,sim);','startup','scroll_reports_use_the_origin_session_for_every_callback'),
 ('origin_product','archive_directory','let (collection,timer)=selection;','directory','origin_archives_have_distinct_directories_under_a_shared_target'),
 ('origin_product','command','let (catalogue,collection)=(cat,col);','command','core_and_origin_archives_run_the_wrapper_snapshot'),
]

def body(text,name):
    p=text.index('fn '+name+'(')
    left=text.index('{',p)
    indent='    ' if text[text.rfind('\n',0,p)+1:p].startswith('    ') else ''
    right=text.index('\n'+indent+'}',left)
    return text[left+1:right]

def check(root,work,tree,env):
    from integration import put
    folder=work/'negative'
    src=folder/'linked/apple/tool/src/build'
    linked=work/'providers'
    folder.mkdir(exist_ok=True)
    if (folder/'linked').exists(): shutil.rmtree(folder/'linked')
    shutil.copytree(linked/'linked',folder/'linked',symlinks=True)
    for file in ('liborigin.a','traced.rs'):
        put_bytes=(linked/file).read_bytes()
        if not (folder/file).exists() or (folder/file).read_bytes()!=put_bytes:
            (folder/file).write_bytes(put_bytes)
    for unit in sorted(set(row[0] for row in control)):
        original=(tree/'apple/tool/src/build'/(unit+'.rs')).read_text()
        module=(linked/'linked/apple/tool/src/build'/(unit+'.rs')).read_text()
        for mod,name,aliases,_,_ in control:
            if unit!=mod: continue
            stock=body(original,'select' if name=='select_with_account' else name)
            if unit=='origin':
                stock=re.sub(r'\brefusal\(','stock_refusal(',stock)
            offset=module.index('{',module.index('fn '+name+'('))+1
            gate=f'\nif std::env::var("ORIGIN_BYPASS").as_deref()==Ok("{unit}.{name}"){{\n{aliases}\nreturn (||{{{stock}\n}})();\n}}\n'
            module=module[:offset]+gate+module[offset:]
        if unit=='origin':
            module+=original[original.index('fn refusal('):].replace('fn refusal(','fn stock_refusal(')
        if unit=='account_origin':
            module+=original[original.index('pub(super) fn hooks('):original.index('/// The account-origin archive,')]
        put(src/(unit+'.rs'),module)
    trace=folder/'observed'
    settings=dict(env,ORIGIN_LINK='1',ORIGIN_WORK=str(folder),ORIGIN_TRACE=str(trace),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
    cmd=['cargo','rustc','--offline','--locked','-p','exact-apple-tool','--lib','--profile','test','--message-format=json','--','--cfg','origin_negative']
    p=subprocess.run(cmd,cwd=tree,env=settings,text=True,stdout=subprocess.PIPE)
    items=[json.loads(line) for line in p.stdout.splitlines() if line.startswith('{')]
    if p.returncode:
        for obj in items:
            if obj.get('message',{}).get('level')=='error':print(obj['message']['rendered'])
        raise RuntimeError('negative control compilation')
    binary=next(m['executable'] for m in items if m.get('executable') and m['target']['name']=='exact_apple_tool')
    cases=[]
    for unit,method,_,name,test in control:
        fn=name if name.startswith('at_') else 'at_origin_'+name
        counts=[]
        for bypass in ('',unit+'.'+method):
            trace.unlink(missing_ok=True)
            p=subprocess.run([binary,test,'--test-threads=1'],env=dict(settings,ORIGIN_BYPASS=bypass),
                             cwd=tree,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            assert p.returncode==0 and '1 passed;' in p.stdout,p.stdout
            hits=trace.read_text().splitlines().count(fn) if trace.exists() else 0
            counts.append(hits)
        print(unit,method,counts,flush=True)
        assert counts[0]>0 and counts[1]==0,(method,counts)
        cases.append(dict(method=unit+'.'+method,test=test,entry=fn,positive=counts[0],bypassed=counts[1]))
    data=dict(command=' '.join(cmd),refused=len(cases),cases=cases)
    (root/'bypasses.json').write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    check(Path.cwd(),Path(os.environ['ORIGIN_WORK']),Path(os.environ['RUST_TREE']),dict(os.environ))
