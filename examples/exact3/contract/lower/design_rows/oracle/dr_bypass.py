"""One real Rust witness per adapter call, rerun with that binding skipped."""
import os, re, shutil, subprocess
from pathlib import Path

here=Path(__file__).parent/'adapter'
names=(here/'entries.txt').read_text().splitlines()


# These entries publish a u32 count or a refusal. Make an otherwise
# successful K call return the refusal while retaining its real trace.
replace_counts={'cl_rows_style','cl_rows_document','cl_rows_messages','cl_rows_types','cl_rows_declared','cl_rows_measure','cl_rows_lexical',
                'cl_rows_capture','cl_rows_class','cl_rows_theme',
                'cl_rows_folded','cl_rows_check','cl_rows_first_failing'}

def instrument(code):
    calls=set(re.findall(r'k::(cl_\w+)\(', '\n'.join(f.read_text() for f in here.glob('*.rs'))))
    assert names==sorted(calls),calls.symmetric_difference(names)
    for name in names:
        start=code.index('pub fn '+name+'(')
        end=code.index('\n}',start)
        fn=code[start:end]
        assert 'Ok(out_ret)' in fn and 'laser_'+name+'(' in fn
        skip='''
    if std::env::var("DR_SKIP").as_deref()==Ok("NAME") {
        std::fs::write(std::env::var_os("DR_MARKER").unwrap(), "NAME").unwrap();
        return Ok(Default::default())
    }
'''.replace('NAME',name)
        witness='''
    static WITNESS: std::sync::Once=std::sync::Once::new();
    WITNESS.call_once(||{
        if let Some(dir)=std::env::var_os("DR_WITNESS"){
            let detail=format!("{}\\n{}",std::env::current_exe().unwrap().display(),
                std::thread::current().name().unwrap_or("-"));
            std::fs::write(std::path::Path::new(&dir).join("NAME"),detail).unwrap();
        }
    });
'''.replace('NAME',name)
        if name in replace_counts:
            witness+="""
    if std::env::var("DR_REPLACE").as_deref()==Ok("NAME") && out_ret!=u32::MAX {
        std::fs::write(std::env::var_os("DR_MARKER").unwrap(), "NAME").unwrap();
        return Ok(u32::MAX)
    }
""".replace("NAME",name).replace('u32::MAX','u64::MAX' if name=='cl_rows_style' else 'u32::MAX')
        fn=fn.replace('    let st = unsafe',skip+'    let st = unsafe').replace('    Ok(out_ret)',witness+'    Ok(out_ret)')
        assert 'DR_SKIP' in fn
        code=code[:start]+fn+code[end:]
    return code


def require_calls(expected,receipts):
    missed=set(expected)-set(receipts)
    assert not missed, sorted(missed)


def check(work,folder,receipts):
    done=set().union(*receipts.values())
    require_calls(names,done)
    results={}
    rejected={}
    for name in names:
        log=work/'skips'/name
        if log.exists():shutil.rmtree(log)
        log.mkdir(parents=True)
        args=(work/'witness'/name).read_text().splitlines()
        assert len(args)==2 and args[1] not in ('main','-'),(name,args)
        binary,test=args
        def invoke(skip,replace=False):
            label='replacement' if replace else 'bypass' if skip else 'original'
            trace=log/label
            trace.mkdir()
            env=dict(os.environ,CL_JOIN_TRACE=str(trace),DR_SKIP=name if skip else '',
                     DR_REPLACE=name if replace else '',
                     DR_MARKER=str(log/('replaced' if replace else 'skipped')),DR_REPLY=str(log/(label+'.reply')))
            env.pop('DR_WITNESS',None)
            p=subprocess.run([binary,'--exact',test,'--test-threads=1'],
                             cwd=folder/'contract/lower',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                             text=True,env=env,timeout=90)
            (log/(label+'.log')).write_text(p.stdout)
            return p.returncode==0 and '1 passed' in p.stdout
        assert invoke(False) and (log/'original'/name).is_file(),(name,test)
        ok=invoke(True)
        assert (log/'skipped').read_text()==name
        try:
            require_calls([name],(f.name for f in (log/'bypass').iterdir()))
        except AssertionError as error:
            assert error.args==([name],)
        else:
            raise AssertionError('skip escaped the completion gate: '+name)
        different=(log/'original.reply').exists() and (not (log/'bypass.reply').exists() or
                    (log/'original.reply').read_bytes()!=(log/'bypass.reply').read_bytes())
        reason='test failure' if not ok else 'output mismatch' if different else 'missing completed call'
        results[name]=[test,reason]
        if name in replace_counts:
            assert not invoke(False,True),('wrong answer survived',name,test)
            assert (log/'replaced').read_text()==name and (log/'replacement'/name).is_file()
            rejected[name]=test
    assert set(rejected)==replace_counts
    return results,rejected
