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

def refusals(work,commands):
    """Failures on the second input leave exactly one published output."""
    import subprocess
    decl=b'pub unsafe extern "C" fn '
    anchor=b'#[no_mangle]\n'
    good=anchor+decl+b'exact_alpha()\n'
    bad=[
        ('missing',None), ('invalid_utf8',b'\xff'), ('no_exports',b'// empty\n'),
        ('anchor_before_prefix',decl+b'bad()'), ('wrong_prefix',anchor+decl+b'bad()'),
        ('duplicate_before_anchor',good+decl+b'exact_alpha('), ('write',good),
    ]
    completed=[]
    for name,source in bad:
        root=work/'refusals'/name
        folder=root/'images'
        src=root/'src'
        folder.mkdir(parents=True)
        src.mkdir()
        (src/'snapshot.rs').write_bytes(good)
        (src/'observation.rs').write_bytes(good)
        if source is not None: (src/'revision.rs').write_bytes(source)
        results=[]
        for arm in ('stock','adapter'):
            out=root/arm
            out.mkdir()
            if name=='write': (out/'revision.rs').mkdir()
            commands.append(f'(in $BUILD/refusals/{name}/images) OUT_DIR=../{arm} $BUILD/{arm}')
            result=subprocess.run([work/arm],cwd=folder,env=dict(os.environ,OUT_DIR=str(out)),
                                  capture_output=True,text=True)
            assert result.returncode==101 and 'panicked at' in result.stderr,result
            reason=result.stderr.split('panicked at',1)[1].split('\n',1)[1].split('\nnote:')[0].strip()
            files={p.name:p.read_bytes() for p in out.iterdir() if p.is_file()}
            assert reason and set(files)=={'snapshot.rs'},(name,reason,files)
            results.append((reason,result.stdout,files))
        assert results[0]==results[1],(name,results)
        completed.append(name)
    return completed
