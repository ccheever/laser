import artifacts
from pathlib import Path
import hashlib, tempfile

def compare(s,r,target,run,e):
    device=artifacts.device()
    args=["--edition=2024","-O","-L","dependency="+str(device.parent),"--extern","exact_gpu_device="+str(device)]
    extras=[]
    for name in ['gp_k','gp_engine','gp_copy','gp_exgl','gp_driver']:
        extras+=['--extern',name+'='+str(s/('lib'+name+'.rlib'))]
    lib=s/"libadapted.rlib"
    run("rustc",*args,"--crate-type=rlib","--crate-name=exact_gpu_painter",
        s/"adapted/gpu/painter/src/lib.rs",*extras,"-L",s,"-o",lib)
    (s/"scene_import.rs").write_text(f'#[path="{r}/tests/support/scenes.rs"] mod scenes;\n')
    # Harvest the pinned lists and synthetic callbacks, stopping before
    # adapter discovery. The real GPU tests still run unchanged in Cargo.
    fixture=(r/"tests/glyph_and_blur.rs").read_text().splitlines(True)
    def lines(lo,hi):
        return "".join(fixture[lo-1:hi])
    with (s/"scene_import.rs").open("a") as f:
        f.write(lines(55,80)+lines(157,212)+lines(281,327)+lines(642,651))
        f.write(lines(1006,1018)+lines(1189,1216))
        f.write("fn eviction()->(PaintList,PaintList){"+lines(458,495)+"(list_a,list_b)}\n")
        f.write("fn repeated()->PaintList{"+lines(1054,1078)+"list}\n")
        f.write("fn rounded()->PaintList{"+lines(1143,1156)+"repro_list}\n")
        f.write("fn clipped()->PaintList{"+lines(1143,1143)+lines(1217,1247)+lines(1262,1272)+"list}\n")
        f.write("fn masked()->PaintList{"+lines(1350,1357)+lines(1394,1396)+"clipped_list}\n")
    results=[]
    for label,path in [('original',target/"release/libexact_gpu_painter.rlib"),('ported',lib)]:
        out=s/label
        out.mkdir(exist_ok=True)
        run("rustc",*args,"oracle/frames.rs","--extern","exact_gpu_painter="+str(path),"-L",s,"-o",s/"frames")
        results.append(run(s/"frames",out))
    assert results[0]==results[1]
    samples=[]
    for line in results[0].splitlines():
        index,name,count=line.split()
        path=index+'.bin'
        a=(s/'original'/path).read_bytes()
        b=(s/'ported'/path).read_bytes()
        if a!=b:
            off=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b)))
            raise ValueError(f"{name} lengths {len(a)}, {len(b)}, first difference {off}")
        samples.append(dict(scene=name,frames=int(count),bytes=len(a),sha256=hashlib.sha256(a).hexdigest()))
    e['frames']=samples
    print(len(samples),"scene calls matched",sum(v['bytes'] for v in samples),"bytes")

    # Compare complete wire bytes, including NaN sign and payload. The
    # fixture captures refusals and state after replies in the same row.
    with tempfile.TemporaryDirectory(dir=s) as directory:
        root=Path(directory)
        for label,path in [('original',target/"release/libexact_gpu_painter.rlib"),('ported',lib)]:
            (root/label).mkdir()
            run("rustc",*args,"oracle/record_cases.rs","--extern","exact_gpu_painter="+str(path),
                "-L",s,"-o",root/"record_cases")
            run(root/"record_cases",root/label)
        digest=hashlib.sha256()
        refused=0
        for i in range(256):
            a,b=[(root/k/f'{i}.bin').read_bytes() for k in ('original','ported')]
            assert a==b,('Record comparison failed',i)
            refused+=a.startswith(b'Err(')
            digest.update(a)
        assert 0<refused<256
        e['record_cases']=dict(cases=256,refused=refused,sha256=digest.hexdigest())
        print(256,'generated submission comparisons matched including',refused,'refusals')
