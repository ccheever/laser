"""Stage the analysis and evaluator ABIs as separate dependency modules."""
import os,hashlib,subprocess,json,shlex
from pathlib import Path

def build(work):
    report={}
    snapshot=json.loads(Path('vendor/inputs.json').read_text())
    for path,expected in snapshot['sha256'].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==expected,path
    web=Path('oracle/vendor/web')
    for name in ('analysis','eval','window','producers'):
        folder=Path('vendor')/name
        parts=[]
        if name=='producers':
            # Shapes and wall time share the same base imports. Keep a
            # single ABI for the base symbols in the main archive.
            source=web/'shapes'
            paths=[source/'writer.lsrk']+sorted(Path(p) for p in snapshot['sha256']
                if Path(p).parent==source and Path(p).name!='writer.lsrk')
            paths+=[web/'timers/writer.lsrk',web/'timers/wall_time.lsrk']
            parts.append('from "types.lsrk" import WebSpan\nfrom "text.lsrk" import base_validate, base_find, base_compare, base_scalar, base_whitespace\nfrom "number.lsrk" import base_digits, base_display')
            for path in paths:
                parts.extend(l for l in path.read_text().splitlines() if not l.startswith('from '))
            files=[]
        elif name=='window':
            # The two public predicates have no dependencies on the window writer.
            selection=(web/'windows/selection.lsrk').read_text()
            parts.append(selection[selection.index('// Ancestry is nearest first.'):])
            files=[]
        else:
            files=(folder/'order').read_text().splitlines()
        for f in files:
            if f.startswith('vendor/base/'):
                base=Path(f).relative_to('vendor/base')
                path=Path(f) if Path(f).exists() else folder/f
                s=path.read_text()
                snap=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
                assert s==(snap/base).read_text(),f
                print(name,base,snap.name)
                if base.name=='number.lsrk':
                    from stage import number
                    s=number(s)
                # The viewport library already exports base. Keep the
                # transitive copy private when linking the three archives.
                s=s.replace('@export_abi\n','').replace('pub fn base_', 'fn base_')
            else:
                s=(folder/f).read_text()
                assert str(folder/f) in snapshot['sha256'],f
            if name=='eval':
                for entry in ('ce_lower','ce_drive'):
                    s=s.replace('pub fn '+entry+'(', '@export_abi\npub fn '+entry+'(')
            parts.extend(l for l in s.splitlines() if not l.startswith('from '))
        body='\n'.join(parts)+'\n'
        file=work/(name+'.lsrk')
        file.write_text(body)
        args=[os.environ['LASER'],'build',file,'--release','--lean','--emit-abi',work,'--static-lib',work/('lib'+name+'.a')]
        report[name]=dict(sha256=hashlib.sha256(body.encode()).hexdigest(),
            command=shlex.join(map(str,args)).replace(str(work),'$TMPDIR').replace(os.environ['LASER'],'$LASER'))
        print('Building',name,flush=True)
        subprocess.run(args,check=True)
        report[name]['provenance']=(work/(name+'.rs')).read_text().splitlines()[1]
    (work/'dependencies.json').write_text(json.dumps(report,indent=2)+'\n')
    return report

if __name__=='__main__': build(Path(os.environ['CARGO_TARGET_DIR'])/'viewport')

def analysis_module(write):
    # Use the plan-analysis port's actual ABI facade and borrowed input layout.
    src=Path('../../plan/analysis/oracle/adapter')
    lib=(src/'lib.rs').read_text()
    code='use super::k::analysis::*;\n'
    code+=lib[lib.index('type Kernel'):lib.index('// The ABI returns')]
    code+=lib[lib.index('fn read_word'):lib.index('pub mod canvas_performance')]
    code+="""
mod viewport {
    pub use exact_plan_analysis::viewport::{Viewport,Preferences,FIELDS};
    include!("analysis/facts.rs");
}
mod wire;
pub mod viewport_reads;
"""
    write('src/vp/analysis.rs',code)
    for path,target in [('plan','wire'),('facts','facts'),('read_wire','read_wire')]:
        write('src/vp/analysis/'+target+'.rs',(src/(path+'.rs')).read_text())
    reads=(src/'viewport_reads.rs').read_text()+'''
use exact_plan_analysis::viewport_reads::Constant;
pub struct Comparison {pub fact:&'static str, pub op:Opcode, pub constant:Constant}
pub struct Media {pub query:String, pub fact:&'static str, pub op:Opcode, pub constant:Constant}
impl Reads {
    pub fn painted(source:&exact_plan_analysis::viewport_reads::Reads)->Self {
        let mut buf=vec![0;FIELDS.len()];
        for (i,f) in FIELDS.iter().enumerate(){
            if !source.reads(f){continue}
            match source.comparisons_for(f) {
                None=>buf[i]=2,
                Some(values)=>{
                    buf[i]=1;
                    for v in values {pair(&mut buf,f,v.op,&v.constant);}
                }
            }
        }
        Self(buf)
    }
}
'''
    write('src/vp/analysis/viewport_reads.rs',reads)
