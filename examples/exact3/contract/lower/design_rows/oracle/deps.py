from join import src,joined
def deps(standalone=False):
    names=['num/'+x for x in 'records decimal lib writer utf8 digits text js'.split()]
    names+=['kernel/style/vendor/kernel/schema/'+x for x in 'types rom common build/rows numbers vocabulary node metrics'.split()]
    names+=['kernel/style/words','forma/core/name']
    inputs=[src/'vendor'/(n+'.lsrk') for n in names]
    inputs.extend(src/f for f in ('params/text.lsrk','design/theme.lsrk','design/scan.lsrk'))
    return '\n'.join(joined(f).expandtabs(2) for f in inputs)+'\n'+providers(standalone)

def providers(standalone):
    """Use the same shared modules as the parent and their live dependencies."""
    import re
    def declaration(path, name):
        body=joined(src/path)
        return re.search(r'^(?:pub )?(?:fn|const) '+name+r'\b.*?(?=^\S|\Z)',body,re.M|re.S)[0]
    return '\n'.join([
        joined(src/'vendor/forma/types.lsrk').expandtabs(2),
        declaration('params/tokens.lsrk','cl_motion_tokens_and_var_tokens'),
        declaration('tags/validation.lsrk','CL_TAGS_BAD') if standalone else '',
        declaration('styles/atom_registry.lsrk','cl_atom_emit'),
        declaration('styles/atom_registry.lsrk','cl_atom_piece'),
        joined(src/'styles/class_store.lsrk'),
        *(joined(src/'shared'/(name+'.lsrk')) for name in ('occurrences','classes','theme','design'))
    ])

def services():
    from cli import reachable
    from groups import sources
    files=[src/'vendor/contract/types/shared'/(f+'.lsrk') for f in ('lexical','inferred')]
    files+=[src/'shared'/(f+'.lsrk') for f in ('locals','scope_walk','messages','font_store','filters','style_check','asset_catalog','row_check')]
    files+=[src/'vendor/contract/syntax/shared/document.lsrk',src/'shared/syntax_index.lsrk']
    files+=[src/'shared/checked_job.lsrk',src/'shared/scans.lsrk',src/'design/retained.lsrk']
    files+=[src/'locales/projection.lsrk']+sources(src/'values')
    # Resolve the shared Forma input modules from the same vendor tree
    # as the parent. Rows receive typed values, so no grammar parser here.
    files += [(src/'vendor/base'/path).with_suffix('.lsrk').resolve()
              for path in (src/'design_rows/base.txt').read_text().splitlines()]
    files.append(src/'design/bind.lsrk')
    roots='cl_catalog_build cl_catalog_fonts cl_catalog_find cl_row_check_begin cl_row_check_next cl_row_check_reply cl_row_check_publish forma_materialize forma_design_merge forma_design_create forma_probe_fold forma_folds_begin forma_folds_refuse forma_folds_create forma_folds_error cl_theme_fold cl_theme_synthetic cl_scan_open cl_scan_find cl_scan_request cl_scan_bind cl_scan_drop cl_checked_open cl_checked_active cl_checked_enter cl_checked_leave cs_ast_open cs_file_publish cs_file_read cs_file_declaration cs_ast_field cs_ast_text cs_ast_child cl_syntax_index cl_syntax_find ct_scope_create ct_scope_resolve ct_ty_create ct_ty_intern ct_ty_find cl_walk_open cl_walk_step cl_locals_push cl_locals_find cl_messages_add cl_messages_write cl_messages_find cl_font_store_add cl_font_store_find cl_measures_add cl_measures_find cl_filter_class cl_style_check_open cl_style_check_value'
    return reachable('\n'.join(joined(f).expandtabs(2) for f in files),roots.split())
