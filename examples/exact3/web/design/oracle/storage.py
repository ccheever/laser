"""Compile a private K session for the native WebDesignLog binding."""
import os, subprocess, json
from pathlib import Path
from stage import root,work

def build():
    # Share the exact private route and decoder used in the portable fold.
    # The owner backend accepts only record-only sibling files. Keep the
    # upstream validator bodies local to this second archive.
    src=(root/'scripts.lsrk').read_text()
    text=(root/'vendor/base/text.lsrk').read_text()
    text=text[text.index('pub fn base_scalar'):text.index('// Case data')].replace('pub fn ','fn ').replace('@export_abi','')
    src=src[src.index('record WebDesignRoute'):src.index('fn web_design_find')]
    (work/'log.lsrk').write_text(text+src+'\n'+(root/'storage.lsrk').read_text())
    cmd=['build','log.lsrk','--owner','WebDesignLog','--release','--lean','--emit-abi','logabi','--static-lib','libdesign_storage.a']
    subprocess.run([os.environ['LASER'],*cmd],cwd=work,check=True)
    subprocess.run(['rustc','--edition=2021','--crate-type=rlib','--crate-name','design_storage',
                    '-O','logabi/log.rs','-L','.','-l','static=design_storage','-o','libdesign_storage.rlib'],cwd=work,check=True)
    return 'laser '+' '.join(cmd)

if __name__=='__main__': build()
