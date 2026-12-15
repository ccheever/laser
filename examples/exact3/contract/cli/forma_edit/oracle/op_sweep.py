from stage import *
import small

def make():
    # Compile the pinned binary-private functions as-is with Cargo's own
    # exact-forma and serde_json artifacts. Reuse the capture encoder only.
    b=(here/'capture.rs').read_text().split('    let dir=')[0]
    b=b.replace('fn capture(', 'fn encode(').replace('Op)>,Value>) {','Op)>,Value>)->(Vec<u8>,Vec<u8>) {')
    b+='    (input,bytes)\n}\n'
    prefix='use serde_json::{json,Value};\nuse exact_forma::Op;\n'
    (work/'op_bodies.rs').write_text(prefix+''.join(small.body('ops',name) for name in ['optional','required','parse_ops'])+b)
    shutil.copy(here/'adapter/packet.rs',work)
    shutil.copy(here/'op_sweep.rs',work)
    root=tree/'target/debug'
    libs=[p for p in root.rglob("lib*") if p.suffix in (".rlib",".so",".dylib")]
    def artifact(name):
        return max((p for p in libs if p.name.startswith('lib'+name+'-')),key=lambda p:p.stat().st_mtime_ns)
    cmd=['rustc','--edition=2024','-Awarnings','-O','op_sweep.rs','-L','native=.','-l','static=forma_edit']
    for path in sorted({p.parent for p in libs}):cmd.extend(['-L','dependency='+str(path)])
    for lib in ['serde_json','exact_forma']:cmd.extend(['--extern',lib+'='+str(artifact(lib))])
    # A response file keeps receipts readable under both Cargo layouts.
    (work/'sweep.args').write_text('\n'.join(cmd[1:])+'\n')
    return ['rustc','@sweep.args']
if __name__=='__main__':
    subprocess.run(make(),cwd=work,check=True)
    subprocess.run(['./op_sweep'],cwd=work,check=True)
