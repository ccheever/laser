"""Mutate JS literals that token-level arithmetic mutation skips."""
import os, subprocess, shutil, sys
from pathlib import Path

def seeds(work):
    src=work/'seed'
    if src.exists(): shutil.rmtree(src)
    src.mkdir()
    names=[]
    for before,after,entry in [('before=node._row','before=node.row','web_modes_child_runtime'),
                               ('modePins=new Map','modePins=new Set','web_window_mode_emit')]:
        file=Path('scripts.lsrk')
        assert file.read_text().count(before)==1
        (src/file).write_text(file.read_text().replace(before,after))
        result=subprocess.run([sys.executable,'-B',str(Path('oracle/mutate.py').resolve())],cwd=src,
                              text=True,capture_output=True)
        (work/(entry+'.log')).write_text(result.stdout+result.stderr)
        assert result.returncode and 'AssertionError' in result.stderr and entry in result.stderr,result.stderr[-1000:]
        names.append([entry,before,after])
    return names

if __name__=='__main__':
    print(seeds(Path(os.environ['TMPDIR'])))
