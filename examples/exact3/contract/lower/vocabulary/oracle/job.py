from pathlib import Path
from cli import reachable, declarations
from shared import PLAN_ROWS, normalized, private
from join import joined

def plan(root):
    # Use the same aggregate as the lead. The scratch adapter also
    # initializes an isolated Plan builder to replay a borrowed Code.
    schema='\n'.join(joined(root/'vendor'/(name+'.lsrk')).expandtabs(2) for name in PLAN_ROWS)
    _,active=declarations(schema)
    src='\n'.join(joined(root/'vendor/plan/shared'/(name+'.lsrk')).expandtabs(2) for name in ('records','builder'))
    _,selected=declarations(reachable(src,['plan_builder_bindings','plan_builder_new']))
    for name in selected.keys() & active.keys():
        if normalized(selected[name])!=normalized(active[name]):
            raise ValueError('Plan builder disagrees with '+name)
    extra='\n'.join(private(body) for name,body in selected.items() if name not in active)
    admission=reachable(joined(root/'shared/admission.lsrk'),['cl_admit_bindings'])
    return '\n'.join([schema,extra,joined(root/'shared/bindings.lsrk'),admission])
