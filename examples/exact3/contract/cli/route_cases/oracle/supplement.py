"""Preserve original failures. Probe the unreachable source variants separately."""
def probes(src,group):
    tests=[]
    def case(prefix):
        return src.split('fn '+prefix,1)[1].split('\n}',1)[0].split('{',1)[1]
    if group=='it/named_windows':
        app=case('the_pages_name_is').split('let main')[0]
        renamed=case('a_rooted_router').split('let renamed = ')[1].split(';')[0]
        tests.append(('probe_names',app+'''
            for s in [APP,APP,ROUTES,ROUTES] { let _=crate::entry::compile(s); }
            let _=crate::entry::compile(&('''+renamed+'));'))
    if group=='it/page_transition':
        source=case('frozen_bakes')
        tests.append(('probe_fields',source.split('let plan =')[0]+'for field in '+source.split('for field in ')[1].split('let error')[0]+'let _=crate::entry::compile(&bad);}'))
    if group=='it/popover_surface':
        variations=case('a_class_choices').split('let plan =')[0]
        tests.append(('probe_popovers',variations+'let _=crate::entry::compile(&source);}'))
    for name,body in tests:
        src+='\nfn '+name+'(){\n'+body+'\n}\n'
    return [name for name,_ in tests],src
