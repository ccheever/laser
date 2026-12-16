"""One negative control per generated Android entry. All variants share one build."""
import os
import re
import subprocess

def check_calls(work,oracle,options,evidence):
    source=(work/'abi/api.rs').read_text()
    entries=[]
    def inject(match):
        body,name,args=match.groups()
        entries.append(name)
        # Challenge the observed return and any edited arguments. Preserve
        # the ordinary call and status handling of the generated binding.
        before=[]
        after=[]
        for arg,ty in re.findall(r'(\w+): &mut ([^,]+)',args):
            if ty.startswith('['):
                before.append(f'let prior_{arg}={arg}.to_vec();')
                after.append(f'{arg}.copy_from_slice(&prior_{arg});')
            else:
                before.append(f'let prior_{arg}=*{arg};')
                after.append(f'*{arg}=prior_{arg};')
        start=body.index('{')+1
        end=body.rindex('    Ok(')
        return (body[:start]+'\n    if std::env::var("GA_SKIP").as_deref()==Ok("'+name+
                '"){return Ok(Default::default());}\n'+''.join(before)+body[start:end]+
                'if std::env::var("GA_CHALLENGE").as_deref()==Ok("'+name+'"){'+
                ''.join(after)+'crate::CHALLENGED.store(true,crate::ORDER);return Ok(Default::default());}\n'+body[end:])
    path=work/'probes.rs'
    pattern=r'^(?P<body>pub fn (ga_\w+|gh_pixels)\(([^\n]*)\) -> Result<[^\n]+?\{\n.*?^\})'
    path.write_text(re.sub(pattern,inject,source,flags=re.M|re.S))
    assert entries==re.findall(r'^pub fn (ga_\w+|gh_pixels)\(',source,re.M) and entries
    from adapter.prepare import keys
    keys(work)
    # Pull in the actual Rust shims for every file claiming full K ownership.
    import csv
    from pathlib import Path
    with (oracle.parent/'coverage.csv').open() as table:
        complete={Path(row['rust_path']).stem for row in csv.DictReader(table) if row['status']=='complete'}
    public=set()
    for module in complete:
        shim=(work if module=='keys' else oracle/'adapter')/(module+'.rs')
        public.update(re.findall(r'k::(ga_\w+|gh_pixels)\(',shim.read_text()))
    assert public and public<=set(entries)
    env=dict(os.environ,GA_PROBES=str(path),GA_KEYS=str(work/'keys.rs'),GA_PUBLIC='',GA_SKIP='',GA_CHALLENGE='',GA_SUBSTITUTE='')
    program=work/'calls'
    subprocess.run(options+['--crate-name','calls','-L','native='+str(work),'-l','static=ga',
        oracle/'adapter/probes.rs.in','-o',program],env=env,cwd=work,check=True)
    subprocess.run([program],env=env,cwd=work,check=True)
    def run(**overrides):
        return subprocess.run([program],cwd=work,env={**env,**overrides},stderr=subprocess.PIPE,timeout=10)
    def sensitive(name,substitute):
        p=run(GA_CHALLENGE=name,GA_SUBSTITUTE=substitute)
        if p.returncode==101 and b'assertion' in p.stderr:
            return True
        assert p.returncode==0 and b'projected answer' in p.stderr,(name,p.stderr)
        return False
    for name in entries:
        p=run(GA_SKIP=name)
        assert p.returncode==101 and b'assertion' in p.stderr,(name,p.stderr)
        assert sensitive(name,''),name
        assert not sensitive(name,'yes'),name
    env['GA_PUBLIC']='yes'
    subprocess.run([program],env=env,cwd=work,check=True)
    for name in sorted(public):
        p=run(GA_SKIP=name)
        assert p.returncode==101 and b'assertion' in p.stderr,(name,p.stderr)
        assert sensitive(name,''),name
        assert not sensitive(name,'yes'),name
    evidence['public_substitutions_refused']=sorted(public)
    print(len(public),'public shim challenges against stock Rust',flush=True)
    evidence['commands'].append('rustc oracle/adapter/probes.rs.in, then skip, perturb after K and substitute the reference observation per export')
    evidence['binding_skips_refused']=entries
    evidence['binding_substitutions_refused']=len(entries)
    print(len(entries),'skipped bindings and reference substitutions refused',flush=True)
