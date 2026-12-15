import os,shutil
from pathlib import Path
s,r=[Path(os.environ[x]) for x in ("S","R")]
out=s/"integrated"
if not out.exists():
    shutil.copytree(r,out,ignore=shutil.ignore_patterns(".git","target"))
src=r/'canvas-painter/src'
dst=out/'canvas-painter/src'
def part(file,start,end):
    text=(src/file).read_text()
    return text[text.index(start):text.index(end)]
# Reuse the public Rust type declarations and unit traits verbatim.
dashes=(src/'dashes.rs').read_text()
a=dashes.index('        let points =')
b=dashes.index('        Ok(Self',a)
dashes=dashes[:a]+'''        if !crate::k::cp_fits(self.runs.len() as u64).unwrap() { return Err(Exhausted) }
        let runs = self.runs.iter().map(|r| u32::try_from(r.points.len()))
            .collect::<Result<Vec<_>,_>>().map_err(|_|Exhausted)?;
        let dots=u32::try_from(self.dots.len()).map_err(|_|Exhausted)?;
        let mut credit=[left.0 as u64];
        if !crate::k::cp_duplicate(&mut credit,&runs,dots).unwrap() {return Err(Exhausted)}
        left.0=usize::try_from(credit[0]).map_err(|_|Exhausted)?;
'''+dashes[b:]
assert dashes.count('        Self::Exhausted')==1
dashes=dashes.replace('        Self::Exhausted',"""        match crate::k::cp_exhausted().unwrap() {
            1 => Self::Transitions,
            2 => Self::Exhausted,
            _ => unreachable!(),
        }""")
(dst/'dashes.rs').write_text(dashes)
(dst/'image.rs').write_text(part('image.rs','pub const IMAGE_BYTES','impl Image'))
(dst/'declarations.rs').write_text(part('translate.rs','pub const RECORDING_POINTS','impl std::fmt::Display'))
(dst/'lib.rs').write_text('''#[link(name="engine",kind="static")]
unsafe extern "C" {}
mod k {include!(concat!(env!("S"),"/abi/engine.rs"));}
pub mod dashes;
mod image;
mod translate;
mod commands;
#[cfg(test)] mod gradient;
#[cfg(test)] mod shapes;
pub use image::{IMAGE_BYTES, Image};
pub use translate::{CanvasError, Context, RECORDING_POINTS};
pub fn canvas_list(lists: &[&[u8]],size:[u32;2])->Result<exact_gpu_painter::PaintList,CanvasError>{
    Context::new(size)?.translate(lists)
}
#[cfg(test)] mod dash_double;
#[cfg(test)] #[path="canvas_tests.rs"] mod tests;
''')
ops=(r/'gpu/painter/src/lib.rs').read_text().split('pub enum CompositeOp {')[1].split('}')[0]
(dst/'ops.rs').write_text('const OPS:&[CompositeOp]=&['+ops+'];')
for f in Path('oracle/adapter').glob('*.rs'):
    shutil.copyfile(f,dst/f.name)
for f in [*src.glob('*tests.rs'),*(src.parent/'tests').rglob('*.rs'),*(src.parent/'dash').rglob('*.rs')]:
    assert f.read_bytes()==(out/f.relative_to(r)).read_bytes()
