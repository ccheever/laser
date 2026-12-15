"""Both private dispatch violations must end in the original unreachable!()."""
import os, signal, subprocess
for src in ['', '1', 'unrelated']:
    for side in ['rust','adapter']:
        run=subprocess.run(['./generate',src],env=dict(os.environ,CS_DECL_PANIC=side),
                           capture_output=True,text=True)
        assert run.returncode==-signal.SIGABRT and 'internal error: entered unreachable code' in run.stderr, (side,src,run)
    print("Matched panic",repr(src))
