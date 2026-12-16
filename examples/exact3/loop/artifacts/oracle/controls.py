"""Test both reachability and use of every generated return value."""
import json, os, re, shutil, subprocess
from pathlib import Path

def controls(root,work,cargo):
    src=root/'loop/src/hourly'
    data=next(n for op,s,n in map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines()) if op=='directory' and s=='side')
    (src/'art_side.txt').write_text(data)
    shutil.copyfile('oracle/private.txt',src/'art_private.txt')
    with (src/'artifacts.rs').open('a') as f:
        f.write('\n'+Path('oracle/adapter/probe.rs').read_text())
    abi=src/'art_abi.rs'
    entries=[]
    # Use a different successful result, including for Boolean functions.
    # The original answers are supplied by the stock probe
    # and read back by the substitution control after the real K call.
    def intercept(m):
        head,name,body=m.groups()
        entries.append(name)
        short=name.removeprefix('lo_artifacts_')
        altered={'policy':'out_ret ^ 1','step':'0','assign':'!out_ret','extend':'!out_ret','counts':'!out_ret',
                 'environment':'0','publish':'0','evidence':'0','parse':'0','steps':'u64::MAX',
                 'plan':'0','option':'u64::MAX','chain':'0','relative':'u32::MAX',
                 'key':'0','refusal':'0','accumulate':'0','directory':'0'}.get(short,'out_ret ^ 1')
        return head+f'''
    let fault_mode=std::env::var("ART_MODE").unwrap_or_default();
    let selected=std::env::var("ART_ENTRY").as_deref()==Ok("{name}");
    if selected && fault_mode=="skip" {{return Err(LaserError::Fail(777))}}
{body}
    if selected {{
        let changed={altered};
        if fault_mode=="challenge" {{return Ok(changed)}}
        if fault_mode=="replace" {{
            let _=std::hint::black_box(changed);
            static INDEX: std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
            let i=INDEX.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            return Ok(std::env::var("ART_GOLD").unwrap().split(',').nth(i).unwrap().parse().unwrap());
        }}
    }}
    if fault_mode=="trace" {{println!("return {name} {{}}",out_ret)}}
    Ok(out_ret)
}}'''
    orig=abi.read_text()
    abi.write_text(re.sub(r'(pub fn (lo_artifacts_\w+)\([^\n]*\{)(.*?)    Ok\(out_ret\)\n}',intercept,orig,flags=re.S))
    assert entries==re.findall(r'pub fn (lo_artifacts_\w+)\(',orig) and entries
    build=subprocess.run(cargo+['--message-format=json','--no-run'],cwd=root,capture_output=True,text=True)
    assert build.returncode==0,build.stderr[-1000:]+build.stdout[-2200:]
    exe=next(info['executable'] for info in map(json.loads,build.stdout.splitlines()) if info.get('executable'))
    def probe(mode,name='',value=''):
        return subprocess.run([exe,'artifact_binding_contract','--nocapture'],cwd=root/'loop',
            env=dict(os.environ,ART_MODE=mode,ART_ENTRY=name,ART_GOLD=value),capture_output=True,text=True,timeout=30)
    good=probe('trace')
    assert good.returncode==0 and '1 passed' in good.stdout,good.stdout+good.stderr
    recorded={}
    for key,value in re.findall(r'return (lo_artifacts_\w+) (\w+)',good.stdout):
        recorded.setdefault(key,[]).append(value)
    assert set(entries)==set(recorded),set(entries)-set(recorded)
    def sensitive(result):
        return result.returncode==101 and '1 failed' in result.stdout
    gold=json.loads((work/'binding_answers.json').read_text())
    assert set(gold)=={name.removeprefix('lo_artifacts_') for name in entries}
    rejected=[]
    for name in entries:
        skip=probe('skip',name)
        assert sensitive(skip) and 'Fail(777)' in skip.stderr,(name,skip.stdout,skip.stderr)
        challenge=probe('challenge',name)
        assert sensitive(challenge),(name,challenge.stdout,challenge.stderr)
        short=name.removeprefix('lo_artifacts_')
        expected=str(gold[short]).lower()
        # Every repeated key request starts on a 16-byte buffer and
        # requires a second call. The retry status is ABI-only.
        replay=[str(2**32-1),expected]*2 if short=='key' else [expected]*len(recorded[name])
        assert recorded[name]==replay,(name,recorded[name],replay)
        substitution=probe('replace',name,','.join(replay))
        assert substitution.returncode==0 and not sensitive(substitution),(name,substitution.stdout,substitution.stderr)
        rejected.append(name)
    return rejected
