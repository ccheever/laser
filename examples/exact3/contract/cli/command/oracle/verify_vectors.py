"""Probe the unmodified verify.rs with a local recorder as the child process."""
from pathlib import Path
import os,random,subprocess,shutil

def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'

def generate(work):
    rng=random.Random(30141)
    sdk=work/'checkout'
    sem=sdk/'semantics'
    sem.mkdir(exist_ok=True,parents=True)
    (sem/'lakefile.toml').write_text('')
    missing=work/'absent'
    tools=work/'recording'
    tools.mkdir(exist_ok=True)
    for name in ['cargo','my cargo']:
        shutil.copyfile(work/'wrapped',tools/name)
        (tools/name).chmod(0o700)
    for name in ['app.contract','日 2.contract','--help']:
        (work/name).write_text('')
    header=Path(__file__).with_name('verify.in').read_text()
    tests=[header]
    def case(argv,filename=None,stage=0,configured=True,exit_code=0):
        index=len(tests)
        root=missing if stage==2 else sdk
        cargo=str(tools/('missing' if stage==3 else 'my cargo')) if configured else 'cargo'
        job=work/('trace-'+str(index))
        env=dict(PATH=str(tools),TEST_SDK=str(root),JOB=str(job),RECORD_DIFFTEST=str(exit_code))
        if configured:env['CARGO']=cargo
        p=subprocess.run(['./wrapped',*argv],cwd=work,env=env,capture_output=True,timeout=10)
        assert not (p.stdout and p.stderr)
        stream=1 if p.stdout else 2 if p.stderr else 0
        reply=p.stdout or p.stderr
        error=b''
        path=(filename or '').encode()
        resolved=str((work/filename).resolve()).encode() if filename else b''
        trace=b''
        if stage==1:
            assert p.returncode==1 and p.stderr.startswith(path+b': ')
            error=p.stderr[len(path)+2:-1]
        if stage==2:assert p.returncode==2 and b'semantics are not at' in p.stderr
        if stage==3:
            assert p.returncode==2 and p.stderr.startswith(b'contract verify: cargo: ')
            error=p.stderr[len(b'contract verify: cargo: '):-1]
            trace=b'\0'.join([os.fsencode(root),os.fsencode(cargo),b'run',b'-q',b'-p',b'contract-difftest',
                               b'--manifest-path',os.fsencode(root/'Cargo.toml'),b'--',b'verify',resolved,b''])
        if stage==4:
            assert p.returncode==exit_code and not reply
            trace=job.read_bytes()
        if stage==0:assert stream!=0
        fields=[('args',b''.join(a.encode()+b'\0' for a in argv)),('root',os.fsencode(root)),('path',path),
                ('file',resolved),('cargo',os.fsencode(cargo) if configured else b''),('job',trace),('error',error),('reply',reply)]
        # Keep the test portable without depending on the scratch prefix.
        call=', '.join(f'{key}: {literal(v.replace(os.fsencode(work),b"/work"))}' for key,v in fields)
        tests.append(f'pub fn test_cli_verify_{index}() -> bool:\n\treturn cli_verify_replay({call},configured: {str(configured).lower()},stage: {stage},stream: {stream},child_status: {exit_code},code: {p.returncode})\n')
    for args in [[],['-h'],['--help','wrong'],['--bad'],['--unknown','-h'],['a','b'],['--types'],['--runner-only'],['x','--help']]:
        case(args)
    for switch in ['--steps','--walks','--walk-seed','--confirm','--prove']:
        for end in [[],['--help'],['-1']]:case(['app.contract',switch,*end])
    for filename in ['missing.contract','']:case([filename],filename,1)
    case(['app.contract'],'app.contract',2)
    case(['app.contract'],'app.contract',3)
    for n in range(72):
        filename=rng.choice(['app.contract','日 2.contract','./--help'])
        fields=[]
        for _ in range(rng.randint(0,7)):
            flag=rng.choice(['--steps','--walks','--walk-seed','--confirm','--prove','--types','--runner-only'])
            fields.append([flag] if flag in ['--types','--runner-only'] else [flag,rng.choice(['','12','4294967297','日本 語'])])
        fields.insert(rng.randrange(len(fields)+1),[filename])
        case([arg for part in fields for arg in part],filename,4,n%2==0,rng.choice([0,1,2,37,127,255]))
    (work/'verify_test.lsrk').write_text('\n'.join(tests))
    print(len(tests)-1,'verify vectors')
