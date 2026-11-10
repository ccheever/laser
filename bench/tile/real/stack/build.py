"""Rebuild every tile executable locally; reuse only pinned incumbent libraries."""
from common import *
import subprocess

def main():
    WORK.mkdir(exist_ok=True)
    # Cargo is the one command whose workspace cwd matters.
    protocol.run(['cargo','build','-p','laser-tile','--release','--example','layer_export','--offline'], RESULTS/'cargo-build.log', cwd=ROOT, env=ENV)
    lib=next((WORK/'target/release/deps').glob('liblaser_tile-*.rlib'))
    run(['rustc','--edition=2024','-O',HERE/'export.rs','--extern','laser_tile='+str(lib),'-L','dependency='+str(lib.parent),'-o',WORK/'export'], 'export-build.log')
    run([WORK/'export', B1/'fixtures/2', WORK/'canonical'], 'export.log')
    common=['xcrun','clang++','-std=c++17','-O3','-ffp-contract=off','-fobjc-arc','-I'+str(ROOT/'bench/tile'),'-I'+str(HERE.parent)]
    frameworks=['-framework','Foundation','-framework','Metal']
    run(common+[HERE/'stack_driver.mm',*frameworks,'-o',WORK/'stack-tile'], 'tile-build.log')
    include=['-I'+str(B0/'llama.cpp/include'),'-I'+str(B0/'llama.cpp/ggml/include')]
    libdir=B1/'llama-build/bin'
    run(common+include+[HERE/'model.mm','-L'+str(libdir),'-Wl,-rpath,'+str(libdir),'-lllama','-lggml-base',B0/'bench/tile/.build/metal-timestamps.dylib',*frameworks,'-o',WORK/'model'], 'model-build.log')
    objects=[next((B0/'bench/tile/.build/llama').glob(str(i)+'-*.o')) for i in range(30)]
    run(common+include+[HERE/'llama_bench.mm',*objects,B0/'bench/tile/.build/metal-timestamps.dylib',*frameworks,'-framework','MetalKit','-framework','Accelerate','-o',WORK/'bench-llama'], 'llama-build.log')
    for binary in ('model','bench-llama'):
        run(['install_name_tool','-change','bench/tile/.build/metal-timestamps.dylib',B0/'bench/tile/.build/metal-timestamps.dylib',WORK/binary], binary+'-link.log')
    driver=next(s.split('=',1)[1] for s in (RESULTS/'export.log').read_text().splitlines() if s.startswith('driver='))
    paths=[WORK/'export',WORK/'stack-tile',WORK/'target/release/examples/layer_export',Path(driver),WORK/'model',WORK/'bench-llama']
    save(RESULTS/'artifact-hashes.json',dict(source_commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(), binaries={str(p):dict(bytes=p.stat().st_size,sha256=sha(p)) for p in paths},sources={str(p.relative_to(ROOT)):sha(p) for p in list(HERE.glob('*.rs'))+list(HERE.glob('*.mm'))}))

if __name__=='__main__': main()
