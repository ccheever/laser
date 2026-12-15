"""Check all forwarding calls using actual test executables from the overlay."""
from pathlib import Path
import json, os, shutil, subprocess
here=Path(__file__).resolve().parent

def probes(work,overlay,run):
    directory=overlay/'contract/lower/examples'
    directory.mkdir(exist_ok=True)
    sample=directory/'expressions_harvest'
    sample.mkdir()
    for key in ['reveal.txt','projection.rs']:
        shutil.copy(work/key,sample/key)
    shutil.copy(here/'shape_types.rs',sample/'shape_types.rs')
    shutil.copy(work/'harvest.rs',sample/'main.rs')
    cmd='cargo build --offline --locked -p contract-lower --example expressions_harvest --message-format=json'
    data=run('adapted_build',*cmd.split(),cwd=overlay)
    binary,=[obj['executable'] for line in data.splitlines() if line.startswith('{')
              for obj in [json.loads(line)] if obj.get('executable') and obj['target']['name']=='expressions_harvest']
    trace=work/'adapted_calls'
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    os.environ['CL_EXPRESSIONS_TRACE']=str(trace)
    observed=run('adapted_vectors',binary,cwd=overlay)
    assert observed==(work/'harvest.log').read_text(), 'adapted harvest differs'
    needed={'cl_expressions_share_pictures','cl_expr_status','cl_expr_code','cl_expr_command_args','cl_declare_shapes','cl_compile_assert_plan','cl_compile_route_pages_plan',
            'cl_expr_static_binding','cl_expr_static_ref','cl_expr_static_data','cl_expressions_derive_name','cl_expr_budget'}
    called={f.name for f in trace.iterdir()}
    assert needed<=called,needed-called
    failed=[]
    for name in sorted(called):
        marker=trace/name
        marker.unlink()
        p=subprocess.run([binary],cwd=overlay,env=dict(os.environ,CL_EXPRESSIONS_SKIP=name),
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert not marker.exists(),name
        if name in {'cl_declare_shapes','cl_expr_command_args','cl_expr_code'}:
            assert p.returncode or p.stdout!=observed,name
        failed.append(dict(name=name,status=p.returncode,answers_changed=p.stdout!=observed))
    return dict(command=cmd,compared=len(observed.splitlines()),bypasses_rejected=failed)
