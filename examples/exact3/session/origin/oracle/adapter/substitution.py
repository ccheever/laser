"""Challenge the linked exact-session crate after the unfiltered suites.

The extra unit test and the actual stock fallback only exist in this
negative-control build. Never mix them into the positive test inventory.
"""
import json, os, re, subprocess
from pathlib import Path

def substitutions(tree,work,names):
    site=work/'tree'
    lib=site/'session/origin_bindings/lib.rs'
    origin=site/'session/src/origin.rs'
    bindings,production=lib.read_text(),origin.read_text()
    stock=(tree/'session/src/origin.rs').read_text()
    reader=stock[stock.index("fn checked_app_id<'a>"):stock.index('/// Pump the writer')]
    reader=reader.replace('fn checked_app_id','fn control_app_id')
    reader+=stock[stock.index('fn authored_id('):stock.index('\n}',stock.index('fn authored_id('))+2]
    probes=Path('oracle/skip.rs').read_text().split('\n',1)[1]
    extra='\n#[cfg(test)]\nmod ses_origin_control {\n use ses_origin_bindings::*;\n'
    extra+=probes.replace('fn main() {','#[test]\nfn compare() {')+'\n}\n'
    # Substitute after the FFI. Use the same per-entry expected expression
    # tested in the separately compiled standalone negative builds.
    installed=[]
    def inject(m):
        installed.append(m[1])
        return f'''if std::env::var("SES_SHADOW").as_deref()==Ok("{m[1]}") {{
        eprintln!("substituted {m[1]}");
        return Ok({m[2]});
    }}'''
    altered=re.sub(r'#\[cfg\(substitute="(ses_origin_\w+)"\)\]\n    let out_ret: \w+ = (.*);',
                   inject,(work/'skip_bindings.rs').read_text())
    assert installed==names
    # On the real invalid-identity case a default success must change the
    # outcome. An adapter that discards K's result masks this challenge.
    point='let result=ses_origin_read('
    pos=production.index('\n',production.index(point))
    fallback='''
        if std::env::var_os("SES_STOCK_ID").is_some() {
            eprintln!("returned stock checked_app_id");
            return control_app_id(app,compiled)
        }'''
    cmd=['cargo','test','--offline','--locked','-p','exact-session']
    case='invalid_collection_identity_or_data_path_precedes_carrier_and_socket_claim'
    test=cmd+['--test','origin_module','--','--exact',case,'--nocapture']
    build=cmd+['--lib','--no-run','--message-format=json']
    def execute(argv,fail=False,markers=(),**env):
        r=subprocess.run(argv,cwd=site,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                         env=dict(os.environ,**env))
        expected='1 failed' if fail else '1 passed'
        assert (r.returncode!=0)==fail and expected in r.stdout and all(m in r.stdout for m in markers),r.stdout[-2300:]
        return r.returncode
    try:
        lib.write_text(altered)
        origin.write_text(production[:pos]+fallback+production[pos:]+'\n'+reader+'\n'+extra)
        artifact=subprocess.check_output(build,cwd=site,text=True)
        binary,=[v['executable'] for v in map(json.loads,artifact.splitlines())
                 if v.get('executable') and v['target']['name']=='exact_session']
        runner=[str(work/'runner')] if os.getenv('SES_ORIGIN_PROFILE') else []
        unit=runner+[binary,'--exact','origin::ses_origin_control::compare','--nocapture']
        execute(unit)
        rejected=[]
        for name in names:
            execute(unit,True,['skipped '+name,'assertion'],SKIP=name)
            execute(unit,True,['challenged '+name,'assertion'],CHALLENGE=name)
            execute(unit,False,['challenged '+name,'substituted '+name],CHALLENGE=name,SES_SHADOW=name)
            rejected.append(name)
        normal=execute(test)
        flipped=execute(test,True,['challenged ses_origin_read',case+' ... FAILED'],CHALLENGE='ses_origin_read')
        stock_mark='returned stock checked_app_id'
        shadow=execute(test,False,[stock_mark],SES_STOCK_ID='1')
        hidden=execute(test,False,[stock_mark,'challenged ses_origin_read'],SES_STOCK_ID='1',CHALLENGE='ses_origin_read')
        return dict(command=' '.join(test),build=' '.join(build),unit=unit[-2],entries=rejected,
                    omitted=len(rejected),substitutions_refused=len(rejected),normal=normal,
                    challenged=flipped,stock_answer=shadow,stock_answer_challenged=hidden,
                    fallback_refused=flipped!=0 and hidden==0)
    finally:
        lib.write_text(bindings)
        origin.write_text(production)
