"""Stream the original Rust answers directly to the independent K driver."""
import os, subprocess

def compare(work,count=1_000_000,groups=('locale','policy','formats')):
    seed=0x9E3779B97F4A7C15
    totals={}
    for group in groups:
        args=[group,str(count),str(seed)]
        log=work/('generated-'+group+'.log')
        with log.open('w') as err:
            with subprocess.Popen(['./vectors',*args],cwd=work,stdout=subprocess.PIPE,stderr=err) as rust:
                with subprocess.Popen(['./probe-driver',*args],cwd=work,stdin=rust.stdout,
                                      stdout=subprocess.PIPE,stderr=err,text=True) as adapter:
                    rust.stdout.close()
                    result=adapter.communicate()[0]
        if adapter.returncode or rust.returncode:
            print(log.read_text()[:4000],flush=True)
            raise SystemExit(f'{group} seed {seed}: Rust {rust.returncode}, adapter {adapter.returncode}')
        rows={key:int(n) for key,n in (line.split() for line in result.splitlines())}
        assert rows and not rows.keys() & totals.keys()
        assert all(n==count for n in rows.values())
        print('Generated',group,rows,flush=True)
        totals.update(rows)
    return dict(seed=seed,entries=totals)
