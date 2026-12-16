"""Compare native CLI streams, status and file output to stock under identical paths."""
import json,subprocess
from pathlib import Path

def cli(s,dest,run,env,ev):
    example=dest/'examples/sc_cli.rs'
    example.write_bytes(Path('oracle/cli.rs').read_bytes())
    result=run('cargo','build','--offline','--locked','-p','exact-game-scenario',
               '--example','sc_cli','--message-format=json-render-diagnostics',cwd=dest,env=env)
    outputs=[json.loads(x) for x in result.splitlines() if x.startswith('{')]
    built,=[m['executable'] for m in outputs if m.get('target',{}).get('name')=='sc_cli' and m.get('executable')]
    work=s/'cli-cases'
    work.mkdir(exist_ok=True)
    (work/'broken').write_bytes(b'\x01')
    tests=[[],['run'],['write','drive'],['run','drive'],['loaded','drive'],['restarted','drive'],
           ['uninterrupted','drive'],['no','drive'],['run','broken'],['loaded','absent'],['write','.'],
           ['run','drive','extra']]
    trace=s/'cli-bindings'
    trace.unlink(missing_ok=True)
    drivers={}
    def check(binary,args):
        output=subprocess.run([binary,*args],cwd=work,capture_output=True,env=dict(env,SC_CLI_TRACE=str(trace)))
        assert output.returncode in (0,2),output.stderr
        return (output.returncode,output.stdout,output.stderr,(work/'drive').read_bytes() if args==['write','drive'] else b'')
    for case in tests:
        expected=check(s/'stock-cli',case)
        if case==['write','drive']: (work/'drive').unlink()
        trace.unlink(missing_ok=True)
        actual=check(built,case)
        for name in trace.read_text().splitlines(): drivers.setdefault(name,case)
        assert actual==expected,(case,actual,expected)
    bindings=set(drivers)
    expected={'sc_command','sc_cli','sc_exit','sc_print_pin','sc_cli_message'}
    # sc_command runs inside sc_cli, with separate native body instrumentation.
    assert expected-{'sc_command'} <= bindings,bindings
    from adapter.bypass import discard, rejected
    for name in sorted(bindings):
        rejected(built,drivers[name],work,env,name)
        if name not in ev["skip_k"]["tests"]: discard(built,drivers[name],work,env,name)
    ev['skip_k']['cli']=drivers
    ev['cli_returned_bindings']=sorted(bindings)
    ev['cli_cases']=tests
    example.unlink()
