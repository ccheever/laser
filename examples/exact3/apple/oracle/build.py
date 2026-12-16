import json, shutil
from pathlib import Path
import join

def build(root, work, laser, run, record, *, owner_abi=True):
    src = work/'apple.lsrk'
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    src.write_text('from "types.lsrk" import AppleRegistry\n'+join.portable())
    (work/'admit.lsrk').write_text(join.admission())
    for impl, name, extra in [(src,'apple',[]),(work/'admit.lsrk','admit',[]),(work/'names.lsrk','names',['--owner','AppleNames'])]:
        if extra:
            impl.write_text(join.names())
            # --owner also invokes rustc to check its generated Rust binding.
            # The fleet build needs only the portable K and its Lean proof.
            if not owner_abi: extra=[]
        abi = work/('abi' if name=='apple' else name+'abi')
        if abi.is_dir():
            shutil.rmtree(abi)
        prefix = ['--symbol-prefix','appleplan'] if name=='admit' else []
        args = [laser,'build',impl,*extra,*prefix,'--release','--lean','--emit-abi',abi,
                '--static-lib',work/f'lib{name}.a','--json']
        info = json.loads(run(args,rung=1))
        assert info['verification_mode']=='lean4'
        approved = info['lean_ir']['approved'] if extra else info['lean_approved']
        total = info['lean_ir']['total'] if extra else info['lean_total']
        record[name] = {'approved':approved,'residual':total-approved}
