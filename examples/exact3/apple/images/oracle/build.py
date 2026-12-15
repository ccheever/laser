from pathlib import Path
import os

def compare(run,work,tree):
    folder=tree/'apple/images'
    for arm,path in [('stock',folder/'build.rs'),('adapter',Path('oracle/adapter/build.rs'))]:
        binary=work/arm
        out=work/(arm+'_out')
        out.mkdir()
        os.environ['OUT_DIR']=str(out)
        run('rustc','--edition=2021',path,'-L',work,'-lstatic=images','-o',binary)
        watch=run(binary,cwd=folder)
        assert watch==Path('oracle/build.tsv').read_text().strip()
    expected={f.name:f.read_bytes() for f in (work/'stock_out').iterdir()}
    assert expected=={f.name:f.read_bytes() for f in out.iterdir()}
    return len(expected)

def cases():
    result=[Path('oracle/build_cases.lsrk').read_text()]
    for i,line in enumerate(Path('oracle/build.tsv').read_text().splitlines()):
        name=line.split('=')[1]
        for phase,text in enumerate((line,name,Path(name).name)):
            step=i*3+phase
            result.append(f'''pub fn test_aim_build_{step}() -> bool:
	var buf: FixedArray[u8,64]=fixed_new()
	let op=aim_build_step(done: {step},ok: true,edit path: buf.as_mut_slice())
	return op=={len(text)*256+phase+1} and buf.as_slice().eq_at(0,b"{text}")
''')
    return result
