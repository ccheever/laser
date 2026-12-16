"""Drive the exact JNI loops with identical fallible local-reference calls."""
import os
from pathlib import Path
def compare(run,work,count):
    src=(Path(os.environ['RUST_TREE'])/'android/session/src/jni.rs').read_text()
    start=src.index('            for (i, c) in commits.into_iter().enumerate()')
    stock=src[start:src.index('            Ok(arr.into_raw())',start)]
    adapted=Path('oracle/adapter/commit.rs').read_text().replace('$crate::','crate::')
    bridge=Path('oracle/adapter/bridges.py').read_text()
    test=work/'commit_test.rs'
    functions=bridge[bridge.index('pub fn commit_decimal'):].split("'''")[0]
    for name,body in [('stock',stock),('adapted',adapted)]:
        functions+='fn '+name+'(env:&mut Env,arr:Array,commits:[Commit;2])->Result<(),usize>{\n'+body+'Ok(())\n}\n'
    test.write_text(functions)
    os.environ['ANDROID_BINDINGS']=str(work/'abi/android_session.rs')
    os.environ['ANDROID_COMMIT_TEST']=str(test)
    run('rustc','--edition=2021','-O','oracle/commit.rs','-L',work,'-lstatic=android_session','-o',work/'commit')
    n=int(run(work/'commit',str(count)))
    assert n==count
    return n
if __name__=='__main__':
    import subprocess
    print(compare(lambda *cmd:subprocess.check_output(cmd,text=True),Path(os.environ['TMPDIR']),2048))
