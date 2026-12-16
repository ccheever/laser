"""Select the lead's published service bodies from its production join."""
from cli import declarations, reachable
from groups import assemble
from shared import private
from join import joined,src

# Export existing operations directly. Keep one copy of every body,
# including helpers already present in the standalone library.
exports={'vocabulary_job':['cl_render_vocabulary'],
         'hints':['cl_hint_open','cl_hint_tag','cl_hint_refusal']}
services={'vocabulary_job':['test_cl_rule_render','test_cl_editor_success','test_cl_editor_errors'],
          'dataset_writer': ['test_cl_dataset_body','test_cl_dataset_failures','test_cl_dataset_begin'],
          'hints': ['test_cl_hint_tags','test_cl_hint_words']}

def examples():
    result=[]
    for name,keys in services.items():
        tests=joined(src/'shared'/(name+'_test.lsrk'))
        result.append(reachable(tests,keys).replace('pub fn test_cl_', 'pub fn test_cl_vocabulary_shared_'))
    return '\n'.join(result)


def add_services(source, siblings):
    # The lead flattens these same imports in groups.assemble. Keep the
    # existing modules for syntax, inference and the shared view lease.
    whole,paths=assemble()
    active=declarations(source)[1]
    external=set()
    for path in siblings:
        external.update(declarations(path.read_text())[1])
    roots=['cl_dataset_write_project','cl_editor_grammar_job','plan_asm_bool']
    exported=set()
    for module,keys in exports.items():
        published=declarations(joined(src/'shared'/(module+'.lsrk')))[1]
        assert set(keys)<=published.keys()
        exported.update(keys)
        roots.extend(keys)
    selected=declarations(reachable(whole,roots))[1]
    extra=[]
    for key,body in selected.items():
        if key in active or key in external: continue
        value=private(body.replace('@export_abi\n',''))
        if key in exported:
            assert value.startswith('fn '+key+'('),key
            value='@export_abi\npub '+value
        extra.append(value)
    return source+'\n'+'\n'.join(extra)
