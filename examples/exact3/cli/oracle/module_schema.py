"""Select whole, unchanged declarations from provider modules."""
import re

def select(folder,containment=None,debug_only=False):
    files=['codegen','wire','codec','rows','unicode','debug','local','pretty','inspect']
    todo={'ms_slug','ms_pascal_slug','ms_kotlin_package','ms_release_json','ms_text'}
    if folder.name=='storage':
        files=['marker']
        todo={'xtc_cache_digest'}
    if folder.name=='toolchain':
        files=['types','writer','core','json','names','release','android_sdk']
        todo={'tc_remedy','tc_host','tc_tag','tc_ReleasePlatform','tc_profile','tc_inventory','tc_policy'}
    if folder.name=='evolution':
        files=['wire','evolution','faults']
        todo={'del_evolution','del_surface','del_fault_request','del_identity','del_sites','del_unknown','del_summary'}
    if folder.name=='bytecode':
        files=['strings','wire','scan','tables','clipboard']
        todo={'cp_bytecode_valid','cp_native_action_entries','cp_clipboard_command',
              'cp_bytecode_empty','cp_bytecode_step'}
    if folder.name=='stamp':
        files=['lib','host_manifest','manifest_impact','stamp']
        todo={'ast_label','ast_event','ast_host_text','ast_step'}
    if folder.name=='session':
        files=['observe','session','root','path_order','cx_keys','overlay_rows','overlays','callbacks']
        todo={'cli_cx_key_step','cli_overlay_get','cli_overlay_put','cli_overlay_clear','cli_overlay_snapshot',
              'cli_compile_session_new','cli_compile_session_check_target',
              'cli_compile_session_check_path_source','cli_session_resume'}
    if folder.name=='keys':
        files=['common','rom','rows']
        todo={'sc_spelling','sc_row_id','sc_group','sc_ci','sc_by_id'}
    if folder.name=='contract_surface':
        files=['surface']
        todo={'cli_surface_newer_rust','cli_publish_before'}
    if folder.name=='devices': files=sorted(p.stem for p in folder.glob('*.lsrk'))
    if folder.name=='location':
        files=sorted(p.stem for p in folder.glob('*.lsrk'))
        todo={'loc_rewrite','loc_lit','loc_list','loc_push','loc_pattern_parts',
              'loc_byte','loc_len','loc_failed','loc_set','loc_alloc'}
    if debug_only:
        todo={'ms_debug'}
    paths=[folder/(s+'.lsrk') for s in files]
    if containment:
        paths+=sorted(containment.glob('*.lsrk'))
        todo|={'ms_release_check','ms_debug'}
    if folder.name=='devices':
        paths.append(folder.parent/'types.lsrk')
        todo={'at_available_rows','at_boot_and_raise','at_devices_message',
              'at_devices_trim','at_human_args','at_human_launch',
              'at_installed_on','at_is_booted','at_list_available',
              'at_os_label','at_parse_launch_pid','at_pool_filename',
              'at_pool_merge','at_rank_rows','at_read_pool_udids',
              'at_read_remembered','at_remembered_path','at_remembered_step',
              'at_spawn_log_stream','at_write_remembered','at_log_predicate','at_parse_ios_version'}
    if folder.name=='providers':
        paths=sorted(folder.rglob('*.lsrk'))+[folder.parents[2]/'vendor/base/json.lsrk']
        todo={'sa_build','web_records_build_refusal'}
    names=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',re.M)
    defs={}
    for path in paths:
        text=path.read_text()
        matches=list(names.finditer(text))
        for i,m in enumerate(matches):
            stop=matches[i+1].start() if i+1<len(matches) else len(text)
            if path.name=='json.lsrk' and path.parent.name=='base' and 'pub fn ' in text[m.start():m.start()+30]:
                continue
            assert m[1] not in defs
            defs[m[1]]=text[m.start():stop]
    used=set()
    while todo:
        key=todo.pop()
        used.add(key)
        if key=='SC_ROM': continue
        todo|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-used
    source='\n'.join(text for k,text in defs.items() if k in used)
    if folder.name in ('evolution','location'):
        # Delivery indents with two spaces. K allows only one convention
        # per source. Change leading whitespace in the temporary join.
        source=re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),source,flags=re.M)
    return paths,source
