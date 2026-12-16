"""Generate the stock-body mutants in the scratch overlay only."""
import re

# The set of operations is derived from the replaced bodies and checked
# against the actual bindings in the adapter sources.
bodies = {
    'lowered': {
        'compile_path_lowered': ['cli_compile_path_warned_in'],
        'compile_publication_in': ['cli_compile_publication_in'],
        'compile_loaded_lowered_with_holes': ['cli_compile_loaded', 'cli_analysis_views',
                                               'cli_analysis_router', 'cli_analysis_envelope'],
        'compile_file_lowered_with_holes': ['cli_analysis_types', 'cli_compile_file_lowered'],
    },
    'build_advice': {
        'compile_in': ['cli_advice_begin', 'cli_advice_resume', 'cli_advice_publish','cli_advice_ranks'],
        'resource_clock_warnings': ['cli_advice_begin','cli_advice_resume'],
        'surface_findings': ['cli_advice_begin','cli_advice_resume'],
    },
    'termination': {
        'summarize': ['cli_termination_summary'],
        'check_app_termination': ['cli_check_app_termination'],
        'check_app_termination_omitting_bindings': ['cli_check_app_termination_omitting_bindings'],
        'check_app_termination_without_entry_maps': ['cli_check_app_termination_without_entry_maps'],
        'check_app': ['cli_entry_table','cli_entry_text'],
        'compile_file_warned': ['cli_termination_warning','cli_compile_file_warned','cli_termination_gather'],
        'check_plan': ['cli_check_termination'],
        'source_map': ['cli_check_termination','cli_entry_text'],
    },
}
collection = ['cli_collection_begin','cli_collection_finish','cli_collection_error','cli_collection_reply']


def body(text, fn):
    begin=text.index('{', re.search(r'\bfn '+fn+r'[(<]', text).end())
    return begin, text[begin:text.index('\n}',begin)+2]


def guarded(names, source):
    args=','.join('"'+n+'"' for n in names)
    return '\n    if cli_k::restore(&['+args+']) {return '+source+';}\n'


def restore(module, original, adapted):
    if module=='collection':
        # Call the original chain, preserving the public return types.
        # compile_in uses a different argument name in the bridge.
        start=original.index('\nfn ported(')
        adapted+=original[start:original.index('/// Compile '+chr(96)+'path'+chr(96)+', an app',start)]
        for fn in ('compile_path_ported','compile_path_ported_for_target',
                   'compile_path_collection_mapped','compile_in'):
            begin,_=body(adapted,fn)
            _,old=body(original,fn)
            if fn=='compile_in':
                old='{let collection_port=port;'+old[1:]
            adapted=adapted[:begin+1]+guarded(collection,old)+adapted[begin+1:]
        return adapted
    if module=='lowered':
        # The production bridge supplies K's encoding choice to enveloped.
        # Keep the untouched signature and byte comparison for the seed.
        start=original.index('\nfn enveloped(')
        adapted+=original[start:original.index('\n}',start)+2].replace('fn enveloped(', 'fn stock_enveloped(')
    if module=='termination':
        adapted='use contract_lower::LIST_STEP_LIMIT;\n'+adapted
    for fn, entries in bodies[module].items():
        begin,_=body(adapted,fn)
        _,old=body(original,fn)
        if fn=='compile_loaded_lowered_with_holes':
            old=old.replace('enveloped(path,', 'stock_enveloped(path,')
        if fn=='compile_file_lowered_with_holes':
            # A reference population uses the original insertion loop and
            # a real BTreeMap. Repack only for the caller's changed type.
            a=old.index('                for (sp, info) in holes')
            b=old.index('                res\n',a)
            loop=old[a:b]
            old=old[:a]+'''                let target = out;
                let mut stock = std::collections::BTreeMap::new();
                let out = &mut stock;
'''+loop+'''                target.reference = Some(stock);
'''+old[b:]
            entries=entries+['cli_hole_index','cli_hole_find']
        adapted=adapted[:begin+1]+guarded(entries,old)+adapted[begin+1:]
    if module=='lowered':
        adapted=adapted.replace('pub(crate) struct TypedHoles {','''pub(crate) struct TypedHoles {
    reference: Option<BTreeMap<HoleKey, contract_types::HoleInfo>>,''')
        adapted=adapted.replace('self.order.iter().map(|&i|', 'self.reference.iter().flat_map(|map| map.iter()).chain(self.order.iter().map(|&i|')
        adapted=adapted.replace('(key, value)\n        })\n    }','(key, value)\n        }))\n    }')
        adapted=adapted.replace('let i = cli_k::holes::cli_hole_find(','''if let Some(map) = &self.reference {return map.get(key);}
        let i = cli_k::holes::cli_hole_find(''')
    return adapted
