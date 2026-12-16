"""Join the data exporter with the runtime's actual Postcard encoder."""
from pathlib import Path
import hashlib, os, re, subprocess
def source():
    def read(path):
        return Path(path).read_text()
    shared = [read('vendor/base/'+f+'.lsrk') for f in ('text','ascii','radix','codec')] + [read('vendor/intl/blob.lsrk')]
    writer = read('pack.lsrk')
    shared.append(writer[writer.index('fn jp_var('):writer.index('fn jp_string(')])
    shared.append(writer[writer.index('fn jp_inner('):writer.index('fn jp_less(')])
    return re.sub(r'^from .*\n','','\n'.join(shared+[read('layout.lsrk')]),flags=re.M)

if __name__=='__main__':
    folder = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'k-intl-pack/ref/js/intl-pack'
    path = Path('export.lsrk')
    path.write_text(source())
    out=Path.cwd()
    subprocess.run([os.environ['LASER'],'build',path,'--lean','--release','--emit-abi',out,
                    '--static-lib',out/'libexport.a'],check=True)
    subprocess.run(['rustc','--edition=2021','oracle/layout.rs','-L',out,'-l','static=export','-o',out/'export'],
                   env=dict(os.environ,K_ABI=str(out/'export.rs')),check=True)
    for name in ['base','collation']:
        path=out/(name+'.records')
        if not path.is_symlink(): path.symlink_to(folder/path.name)
    subprocess.run([out/'export'],check=True)
    for row in Path('oracle/layout.sha256').read_text().splitlines():
        digest,name=row.split()
        assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==digest,name
