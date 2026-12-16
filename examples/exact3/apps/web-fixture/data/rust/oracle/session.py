# Build the ABI and the query as one module so there is one definition
# of the ABI header and of the base text functions.
abi=root/'vendor/session'
snapshot=max(p for p in (base/'base/snapshot').iterdir() if p.name.isdigit())
assert (abi/'vendor/base/text.lsrk').read_bytes()==(snapshot/'text.lsrk').read_bytes()
parts={k:(abi/(k+'.lsrk')).read_text() for k in (abi/'order').read_text().split()}
state=parts['types']+(abi/'session.lsrk').read_text()+(abi/'owner.lsrk').read_text()
logic='\n'.join(parts.values())+'\n'+(root/'port.lsrk').read_text()
(work/'state.lsrk').write_text(state)
(work/'logic.lsrk').write_text(logic)
env.update(LABI_BINDINGS=str(work/'bindings/logic.rs'),LABI_OWNER=str(work/'owner/state.rs'))
ev['session_files']={str(f.relative_to(abi)):digest(f) for f in sorted(abi.rglob('*')) if f.is_file()}
run(2,laser,'build','state.lsrk','--owner','LabiRecorders','--lean','--release','--emit-abi','owner','--static-lib','libstate.a')
proof=json.loads(run(2,laser,'verify','logic.lsrk','--lean','--json'))
ev['session_lean']={'approved':proof['lean_approved_sites'],'residual':proof['lean_total_sites']-proof['lean_approved_sites']}
run(2,laser,'build','logic.lsrk','--lean','--release','--emit-abi','bindings','--static-lib','liblogic.a')
args=['rustc','--edition=2021','-O','-Cpanic=abort','-L','dependency=deps','-L','native=.']
seam=['--extern','exact_data_seam='+libs['exact_data_seam']]
stock=['--extern','exact_logic_abi='+libs['exact_logic_abi']]
run(2,*args,abi/'oracle/adapter/lib.rs','--crate-name=abi_k','--crate-type=rlib',*seam,
    '--extern','exact_plan='+libs['exact_plan'],'-o','libabi_k.rlib')
run(2,*args,rust/'apps/web-fixture/data/rust/src/lib.rs','--crate-name=reference','--crate-type=cdylib',
    *seam,*stock,'-o','reference.so')
run(2,*args,root/'oracle/shell.rs','--crate-name=letters','--crate-type=cdylib',*seam,
    '--extern','exact_logic_abi=libabi_k.rlib','-lstatic=logic','-lstatic=state','-o','letters.so')
run(2,*args,root/'oracle/dispatch.rs',*stock,*seam,'-o','dispatch')
ev['session']=run(2,'./dispatch').strip()
print(ev['session'],flush=True)

bad=subprocess.run([work/'dispatch'],env=dict(env,R9='wf_query',ITERATE='1'),cwd=work,capture_output=True)
assert bad.returncode!=0 and b'input ' in bad.stderr,bad.stderr[-500:]
ev['session_control']='altered query refused through exact_logic_call'
