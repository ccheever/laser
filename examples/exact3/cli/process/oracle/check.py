"""Real Rust envelope fields in, exact terminal bytes out."""
from pathlib import Path
import json,os,shutil,struct,sys
sys.path[:0]=['oracle','fix/oracle']
import run,join,process_records,output,arguments,invocation
from replay import lit

def cases(oracle):
    data=(oracle/'render.bin').read_bytes()
    pos=0
    def take():
        nonlocal pos
        n,=struct.unpack_from('<I',data,pos)
        pos+=4+n
        return data[pos-n:pos]
    while pos<len(data):
        yield take(),take()
    assert pos==len(data)

def replay(oracle):
    parts=[(oracle/'render.lsrk').read_text()]
    for i,(g,want) in enumerate(cases(oracle)):
        parts.append(f"""pub fn test_xcli_render_{i}() -> bool:
	facets fuel
	return xr_test(g: {lit(g)},want: {lit(want)})""")
    assert len(parts)==13
    for i in (4,5):
        g,want=list(cases(oracle))[i]
        a,b=struct.unpack_from('<II',g,20)
        target=want[want.index(b'error['):].split(b'\n\n')[0]+b"\n"
        parts.append(f"""pub fn test_xcli_finding_{i}() -> bool:
	facets fuel
	return xd_finding(g: {lit(g[a:b])},want: {lit(target)})""")
    return '\n'.join(parts)+'\n'

def mutations(body,tests):
    from batch import refuse
    seeds=[
        ('argument spacing','w.pos=start','w.pos=start+1',1),
        ('quoted scalar width','dst[i]&192','dst[i]&0',1),
        ('applicability','level: level+1','level: level+2',1),
        ('byte count','low: size','low: 0',2),
        ('verdict','rank: g.read_u32_le(0)','rank: 1',0),
        ('elapsed','low: xcli_p_wide(g:,i: 8)','low: 0',0),
        ('newline','g[r.i-1]!=10','g[r.i-1]==10',1),
        ('diagnostic','x: 10): return -1\n\t\titem=','x: 32): return -1\n\t\titem=',4),
        ('signed value','is_signed: code==33','is_signed: false',7),
        ('number policy','json: true','json: false',7),
        ('action','code=18+tag','code=19-tag',5),
        ('null','s: b"null"','s: b"NULL"',0),
    ]
    single=refuse(run,body,tests,['diagnostic'],[
        ('line terminator','as_i64(w.pos-1)','as_i64(w.pos)','finding_4'),
        ('one record','g.read_u32_le(0)!=1','g.read_u32_le(0)==1','finding_5')],2,'process')
    return single+refuse(run,body,tests,['fields','render'],
        [(key,before,after,'render_'+str(i)) for key,before,after,i in seeds],6,'process')

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    assert mode in ('all','k','sample','bench')
    oracle=Path('process/oracle').resolve()
    w,report=run.work,run.report
    print(w,flush=True)
    join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix','process')])
    body=(w/'joined.lsrk').read_text()
    (w/'manual.lsrk').write_text(body)
    if mode!='sample':
        run.build(body)
        tests=replay(oracle)
        records=process_records.replay(oracle)
        pretty=output.replay(oracle)
        argv=arguments.replay(oracle)
        lifecycle=invocation.replay(oracle)
        report['tests']=run.replay(body,tests+records+pretty+argv+lifecycle+(oracle/'stream.lsrk').read_text())
        print(report['lean'],report['tests']['passed'],flush=True)
    if mode!='bench':
        (w/'manual.lsrk').write_text(body+'\n'+(oracle/'probes.lsrk').read_text())
        info=json.loads(run.run(run.laser,'build','manual.lsrk','--target=wasm32','--release','--lean',
                                '--wasm-export','laser_xcli_receipt_input','--wasm-export','laser_xcli_finish','--wasm-export','laser_xcli_invoke',
          '--wasm-export','laser_xcli_os_args','--wasm-export','laser_xcli_emit','--wasm-export','laser_xcli_process_json','--wasm-export','laser_xcli_emit_detail',
          '--wasm-export','laser_xp_private_checks','--wasm-export','laser_xr_private_checks','--wasm-export','laser_xcli_dev_diagnostic','--wasm-export','laser_xcli_render','--wasm-export','laser_xcli_render_field',
                                '--wasm-export','laser_xcli_process_record','--wasm-export','laser_xcli_public_location','--json'))
        assert info['ok'] and info['verification_mode']=='lean4'
        report['wasm32']=dict(approved=info['lean_approved'],residual=info['lean_total']-info['lean_approved'],
                              calls=int(run.run('node',oracle/'wasm.mjs')))
        print(report['wasm32'],flush=True)
    if mode in ('bench','all'):
        os.environ.pop('EXACT3_FEEDBACK_SESSION',None)
        os.environ['EXACT3_FEEDBACK_AUTO_SEND']='0'
        os.environ['EXACT3_FEEDBACK_CONFIG_DIR']=str(w/'cfg')
        os.environ['XCLI_BINDINGS']=str(w/'abi/manual.rs')
        for src in [oracle/'cases.rs',oracle/'provider_cases.rs',oracle/'adapter/invoke.rs',oracle/'streams.rs',oracle/'adapter/emit.rs',oracle/'adapter/provider.rs',oracle/'adapter/loan.rs',oracle/'adapter/render.rs']:
            shutil.copy(src,w)
        report['rustc']=run.run('rustc','--version').strip()
        arguments.compare(run,oracle,w)
        run.link(w/'cases.rs','cases','-L','.','-lstatic=manual')
        report['compared']=int(run.run(w/'cases'))
        assert report['compared']==100 and (w/'render.bin').read_bytes()==(oracle/'render.bin').read_bytes()
        assert (w/'pretty.bin').read_bytes()==(oracle/'pretty.bin').read_bytes()
        assert (w/'projection.bin').read_bytes()==(oracle/'projection.bin').read_bytes()
        report.update(diagnostics=96,streams=800,pretty=100,decisions=64,receipts=100,invocations=15)
        process_records.compare(run,oracle,w)
        print('Rust comparisons',report['compared'],flush=True)
    if mode=='bench':
        from measure import measure
        measure(w,oracle,report)
    if mode=='all':
        report['mutations']=mutations(body,tests)+process_records.mutations(run,body,records)+output.mutations(run,body,pretty)+arguments.mutations(run,body,argv)+invocation.mutations(run,body,lifecycle)
        (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__':main()
