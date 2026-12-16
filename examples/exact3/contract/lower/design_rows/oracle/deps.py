from join import src,joined
def deps():
    names=['num/'+x for x in 'records decimal lib writer utf8 digits text js'.split()]
    names+=['kernel/style/vendor/kernel/schema/'+x for x in 'types rom common build/rows numbers vocabulary node metrics'.split()]
    names+=['kernel/style/words','forma/core/name']
    inputs=[src/'vendor'/(n+'.lsrk') for n in names]
    inputs.extend(src/f for f in ('params/text.lsrk','design/theme.lsrk','design/scan.lsrk'))
    return '\n'.join(joined(f).expandtabs(2) for f in inputs)+'\n'+providers()

def providers():
    """Use the same shared modules as the parent and their live dependencies."""
    import re
    def declaration(path, name):
        body=joined(src/path)
        return re.search(r'^(?:pub )?(?:fn|const) '+name+r'\b.*?(?=^\S|\Z)',body,re.M|re.S)[0]
    return '\n'.join([
        joined(src/'vendor/forma/types.lsrk').expandtabs(2),
        declaration('params/tokens.lsrk','cl_motion_tokens_and_var_tokens'),
        declaration('tags/validation.lsrk','CL_TAGS_BAD'),
        declaration('styles/atom_registry.lsrk','cl_atom_emit'),
        declaration('styles/atom_registry.lsrk','cl_atom_piece'),
        joined(src/'styles/class_store.lsrk'),
        *(joined(src/'shared'/(name+'.lsrk')) for name in ('occurrences','classes','theme','design'))
    ])
