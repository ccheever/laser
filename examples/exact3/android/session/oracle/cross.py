"""Optional local cross checks using already installed tools and generated C."""
import os,platform,shutil
from edges import edges

def check(run,work):
    result={}
    toolchain=os.environ.get('ANDROID_X86_TOOLCHAIN')
    if toolchain:
        assert platform.system()=='Darwin','the supplemental x86 executable uses Darwin'
        root=work/'x86'
        (root/'abi').mkdir(exist_ok=True,parents=True)
        shutil.copyfile(work/'abi/android_session.rs',root/'abi/android_session.rs')
        run('clang','-arch','x86_64','-std=c11','-O3','-ffp-contract=off','-c',work/'abi/android_session.c','-o',root/'session.o')
        run('ar','rcs',root/'libandroid_session.a',root/'session.o')
        rust=['rustup','run',toolchain,'rustc']
        def cross(*cmd):
            if cmd[0]=='rustc':
                return run(*rust,'--target','x86_64-apple-darwin',*cmd[1:])
            return run(*cmd)
        result['x86_64-apple-darwin']=dict(rustc=run(*rust,'--version').strip(),
                                         edges=edges(cross,root,1000000))
    if os.environ.get('ANDROID_ELF_CHECK')=='1':
        root=work/'elf'
        root.mkdir(exist_ok=True)
        os.environ['ZIG_GLOBAL_CACHE_DIR']=str(root/'global')
        os.environ['ZIG_LOCAL_CACHE_DIR']=str(root/'local')
        sources=[work/'abi/android_session.c',*sorted((work/'motion/abi').glob('*.c'))]
        assert any(p.name=='motion.c' for p in sources)
        objects=[]
        for src in sources:
            dst=root/(src.stem+'.o')
            run('zig','cc','-target','x86_64-linux-musl','-std=c11','-O0','-ffp-contract=off','-c',src,'-o',dst)
            objects.append(dst)
        obj=root/'session-motion.o'
        run('ld.lld','-r',*objects,'-o',obj)
        header=obj.read_bytes()[:20]
        assert header[:6]==b'\x7fELF\x02\x01' and header[16:20]==b'\x01\x00\x3e\x00'
        result['x86_64-linux-musl']=dict(relocatable_link=True,inputs=[p.name for p in sources],
                                         zig=run('zig','version').strip(),linker=run('ld.lld','--version').strip())
    return result
