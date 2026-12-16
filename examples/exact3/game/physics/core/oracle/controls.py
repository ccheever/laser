"""Look for an observable effect from a deliberately altered successful return."""
from hashlib import sha256
import subprocess

# Never credit another operation, a timeout, or a change to the trace marker.
# Shared dispatchers must fail their own paired public test.
DIRECT={'pc_math':'math_operations','pc_lanes':'lane_operations',
        'pc_row_encode':'fixed_rows','pc_row_decode':'fixed_rows',
        'pc_settings':'settings_operations','pc_request_finish':'query_edges'}

def probe(api,candidates,env,path,limit=None):
    direct=DIRECT.get(api.split('.')[0])
    ordered=sorted(candidates,key=lambda x:(x[1]!='entries',x[1] not in ('core','profile'),'pc_contract_' not in x[2],x[0],x[1],x[2]))
    if direct:ordered=[x for x in ordered if tuple(x[1:3])==('entries',direct)]
    downstream=None
    for index,(_,package,name,binary,cwd) in enumerate(ordered[:limit]):
        if downstream and index>=3:break
        cmd=[str(binary),'--exact',name,'--include-ignored']
        ctx=dict(env,PC_CALLS=str(path),PC_FLIP_K=api,PC_EFFECT='1')
        def execute(control):
            path.write_text('')
            run_env=dict(ctx,PC_REFERENCE='1') if control else ctx
            r=subprocess.run(cmd,cwd=cwd,env=run_env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                             text=True,timeout=15)
            lines=path.read_text().splitlines()
            if lines.count('~'+api)!=1:return None
            if r.returncode:
                if control or 'FAILED' not in r.stdout:return None
                return r.returncode,None
            if '1 passed;' not in r.stdout:return None
            # Only inputs of *later* K calls made by the adapter. The injected
            # value and the binding's own diagnostics are never in this digest.
            trace='\n'.join(line for line in lines if line.startswith('@'))
            return 0,sha256(trace.encode()).hexdigest()
        try:
            first=execute(False)
            if not first:continue
            proof=dict(command=cmd,package=package,exit=first[0])
            if first[0]:
                if not execute(True):continue
                return dict(proof,observed='test failure')
            if direct:continue
            baseline=execute(True)
            if not baseline or baseline==first:continue
            if baseline==execute(True) and first==execute(False):
                downstream=dict(proof,observed='changed downstream inputs',
                            reference_sha256=baseline[1],altered_sha256=first[1])
        except subprocess.TimeoutExpired:
            continue
    return downstream
