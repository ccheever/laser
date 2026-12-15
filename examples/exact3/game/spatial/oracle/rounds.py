"""Compile the original private ring and ray routines with a recording key sink."""
from pathlib import Path
import os,sys,shutil
src=Path(os.environ['RUST_TREE'])/'game/spatial/src'
dst=Path(sys.argv[1])
shutil.copy(src/'shape.rs',dst)
search=(src/'search.rs').read_text()
index=(src/'index.rs').read_text()
def between(src,a,b):
    i=src.index(a)
    return src[i:src.index(b,i)]
def method(name):
    start=index.index('    pub fn '+name+'(')
    return index[start:index.index('\n    }',start)+6]+'\n'
text='''
#![allow(dead_code)]
mod shape;
mod search {
use super::shape::{axes,clip,magnitude,Wide};
type Key=[i32;3];
type Fallback=(u32,Option<(Key,Key)>,Option<(Key,Key)>);
type Jobs=Vec<(Key,Key)>;
enum Seed{Unbudgeted,CellRangeShort}
const LIMIT:i32=1<<18;
struct Index{size:f32}
impl Index{
    fn seeded(&self,_:Seed)->bool{false}
'''+method('cell')+method('cells_of')+'''}
struct View{occupied:Option<(Key,Key)>,index:Index}
'''+between(search,'pub(crate) const SLACK:',"impl<'a> View<'a>")+'''
impl View {
    fn occupied(&self)->u64{self.occupied.map_or(0,volume)}
    fn keys(&self,_:u32,b:(Key,Key),_:Option<(Key,Key)>,_:&mut u64,j:&mut Jobs)->bool{j.push(b);true}
'''+search[search.index('    pub(crate) fn ring('):]
(dst/'main.rs').write_text(text+(Path('oracle/rounds.rs').read_text())+'}\nfn main(){search::capture()}\n')
