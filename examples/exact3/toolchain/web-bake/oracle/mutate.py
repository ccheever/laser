"""Run a single K replay against the committed oracle from a kmutate copy."""
from sources import sections,join
import subprocess,sys,tempfile,os
from pathlib import Path
files={'work':['lib','oracle/work','oracle/counts'],'refusal':sections['refusal']+['oracle/format','oracle/errors']}
files['vm']=sections['interp']+['oracle/evaluate','oracle/limits','oracle/modules','oracle/nan']
files['cli']=sections['cli']+['oracle/guest_cases','oracle/cli_cases','oracle/publication','oracle/diagnostics']
files['guest']=sections['guest']+['oracle/guest_cases']
laser=os.environ['LASER']
group=sys.argv[1]
with tempfile.TemporaryDirectory() as tmp:
    tmp=Path(tmp)
    if group=='engine':
        # names.lsrk is a table of wasmparser's; check.py regenerates it.
        if Path('names.lsrk').read_text()!=Path(os.environ['TMPDIR'],'names.expected').read_text(): sys.exit(1)
        # First the R11 generator: a native build of the mutant engine
        # against wasmi on 200,000 seeded modules. It refuses most faults in
        # about a minute. A survivor then meets the full vm replay below.
        (tmp/'wb.lsrk').write_text(join(sections['interp']))
        subprocess.run([laser,'build','wb.lsrk','--release','--emit-abi','abi','--static-lib','libwb.a'],
                       cwd=tmp,check=True,stdout=subprocess.DEVNULL)
        # check.py keeps the generator's link line; the mutant changes no signature.
        args=Path(os.environ['TMPDIR'],'wasm_inputs.args').read_text().split('\n')
        subprocess.run(['rustc',*filter(None,args),'-O','-L',str(tmp),'-lstatic=wb','-o',str(tmp/'wasm_inputs')],
                       env={**os.environ,'WB_DIR':str(tmp)},check=True)
        if subprocess.run([tmp/'wasm_inputs','200000','8602549806002536449'],cwd=tmp).returncode: sys.exit(1)
        group='vm'
    path=tmp/'wb.lsrk'
    body=join(files[group])
    if group=='guest':
        import re
        traces=re.findall(r'(?m)^pub fn test_wb_guest_trace_.*\n\t.*',Path('oracle/publication.lsrk').read_text())
        assert traces
        body+='\n'+'\n'.join(traces)
    path.write_text(body)
    # The 10M-fuel vm vectors need more Pilot steps than the default.
    pilot=['--pilot-fuel','4000000000'] if group=='vm' else []
    subprocess.run([laser,'test',path,*pilot],check=True)
