"""Select the lead's published service bodies from its production join."""
from cli import declarations, reachable
from groups import assemble
from shared import private

def add_services(source, siblings):
    # The lead flattens these same imports in groups.assemble. Keep the
    # existing modules for syntax, inference and the shared view lease.
    whole,paths=assemble()
    active=declarations(source)[1]
    external=set()
    for path in siblings:
        external.update(declarations(path.read_text())[1])
    roots=['cl_dataset_write_project','plan_asm_bool']
    selected=declarations(reachable(whole,roots))[1]
    extra=[]
    for key,body in selected.items():
        if key in active or key in external: continue
        extra.append(private(body.replace('@export_abi\n','')))
    return source+'\n'+'\n'.join(extra)
