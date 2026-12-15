"""Every independent exclusion must change a previously admissible job."""
def gates():
    for name,fields,defaults in (
        ('activation_cache_eligible','development paint edits sites embed fragment cold_region',{}),
        ('transaction_lazy_eligible','development fragment embed edit_only split visit timers_active events tools sequences drawings media modules window persisted virtualized platforms',{}),
        ('transaction_release_single_session','development fragment embed edit_only regions visit platforms window split',{'nodes':'47','split':'true'}),
        ('transaction_no_delivery_routed','development cold fetches resources mutations timers commands drawings platforms window',{}),
        ('transaction_cold_patch_eligible','tx_split development restore_readers split_regions visit platforms focus scoped_ids retire list_windows virtualized mode_children split drawing worlds modules motion media mode_sheet count_platform viewport_lists persisted leaf_updates',{'nodes':'48'}),
        ('transaction_defer_nav_eligible','tx_split development startup visit embed split resources guards redirects query parse_url typed_params dynamic_routes',{'tx_split':'true'}),
        ('transaction_newest_only_no_resources','development split single resources',{'split':'true','modes':'b"\\x00"'}),
        ('transaction_no_resources','development split single resources',{'split':'true'}),
    ):
        values=dict.fromkeys(fields.split(),'false')
        values.update(defaults)
        def call(options):
            args=', '.join(k+': '+v for k,v in options.items())
            return f'web_{name}({args})'
        lines=[f'pub fn test_web_transaction_gate_{name}() -> bool:', '\tfacets fuel',
               f'\tif not {call(values)}: return false']
        for flag in fields.split():
            change=values.copy()
            change[flag]='true' if values[flag]=='false' else 'false'
            expected=flag=='single' or (flag=='tx_split' and 'nodes' in values)
            lines.append('\tif '+('not ' if expected else '')+call(change)+': return false')
        if 'modes' in values:
            for mode in ['b""','b"\\x00\\x02"']:
                lines.append('\tif '+call(dict(values,modes=mode))+': return false')
        if 'nodes' in values:
            for count in ['47','48']:
                lines.append('\tif '+('not ' if count=='48' else '')+call(dict(values,nodes=count,split='false'))+': return false')
        lines.append('\treturn true')
        yield '\n'.join(lines)+'\n'
