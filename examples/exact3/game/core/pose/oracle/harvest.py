"""Log the actual arguments and Rust results in a private copy of the pin."""
from pathlib import Path
import os, shutil
root = Path(os.environ['RUST_TREE'])
here = Path(__file__).resolve().parent
shutil.copytree(root, 'reference', symlinks=True)
Path('trace').mkdir()
Path('complete').mkdir()
path = Path('reference/game/core/src/hier/affine.rs')
code = path.read_text()

def wrap(signature, after, before=''):
    global code
    i=code.index(signature)
    prefix=code[code.rfind('\n',0,i)+1:i]
    indent=prefix[:len(prefix)-len(prefix.lstrip())]
    start=code.index('{',i)+1
    end=code.index('\n'+indent+'}',start)
    code=code[:start]+before+'\nlet answer=(||{'+code[start:end]+'\n})();\n'+after+';\nanswer'+code[end:]

wrap('fn child(', 'capture::child(self,local,hier,root,answer,before)', 'let before=hier.work().compositions;')
wrap('fn stored(', 'capture::stored(w,e,answer)')
wrap('fn affine(', 'capture::emit(2,self.matrix.is_some() as u32,0,&[&capture::frame(self)],0,answer.columns().as_flattened())')
wrap('fn mul(', 'capture::emit(3,0,0,&[self.columns().as_flattened(),o.columns().as_flattened()],0,answer.columns().as_flattened())')
wrap('fn inverse(', 'capture::emit(4,0,hier.faults.get() as u32,&[self.columns().as_flattened()],0,answer.columns().as_flattened())')
wrap('fn nearest(', 'capture::emit(5,0,hier.faults.get() as u32,&[self.columns().as_flattened()],0,&capture::pose(answer))')
wrap('fn finite(p:', 'capture::emit(6,0,0,&[&capture::pose(p)],answer as u32,&[])')
wrap('fn finite(self', 'capture::emit(7,0,0,&[self.columns().as_flattened()],answer as u32,&[])')
wrap('fn invertible(', 'capture::emit(8,0,hier.faults.get() as u32,&[self.columns().as_flattened()],answer as u32,&[])')
path.write_text(code+'\n'+(here/'harvest.rs').read_text())
# Capture admission in the same per-test stream, including presentation reads.
path.parent.parent.joinpath('hier.rs').write_text(
    path.parent.parent.joinpath('hier.rs').read_text()+'\npub(crate) use affine::capture;\n')
path=path.parent.parent/'pose.rs'
code=path.read_text()
wrap('fn admit_world_pose(&self, index:', '''
    let pages=self.store.own_pages::<WorldPose>()!=0;
    let own=self.store.own_has_slot(self.store.slot::<WorldPose>(),index);
    let raw=self.hier.fault(crate::HierFault::CopyAsGiven);
    let bits=pages as u32+2*own as u32+4*raw as u32;
    use crate::hier::capture;
    capture::emit(10,bits,0,&[&capture::pose(row.0)],u32::try_from(self.pose_admissions()-before).unwrap(),&capture::pose(answer))''',
    'let before=self.pose_admissions();')
path.write_text(code)
