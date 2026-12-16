"""Build a test overlay using the shared schema marshaller. No edits to the reference."""
from pathlib import Path
import os, sys, shutil
here=Path(__file__).resolve().parent
syntax=here.parents[2]
sys.path.insert(0,str(syntax/'normalize/oracle/adapter'))
import marshal_ast
from ids import ids
if not Path('work').exists():
    shutil.copytree(os.environ['RUST_TREE'],'work',symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
src=Path('work/contract/syntax/src')
codec=marshal_ast.generate(True)
a=codec.index('        let [e0, e1')
b=codec.index('\n    }',a)
codec=codec[:a]+'''        let extents=self.extents.write(w);
        let names=self.names.write(w);
        let sources=self.sources.write(w);
        let margins=self.margin_values.write(w);
        let ids=self.expressions.0.iter().map(|(id,v)|{
            let fields=[id.write(w),v.write(w)]; w.row(175,0,&fields) as u32
        }).collect::<Vec<_>>();
        w.items.extend(ids);
        let ranges=w.range(1,self.expressions.0.len());
        let expressions=w.row(17,0,&[ranges]);
        let collections=self.collections.write(w);
        let bag=self.vnext.write(w);
        w.row(16,0,&[extents,names,sources,margins,expressions,collections,bag])'''+codec[b:]
codec+='''
impl Wire for crate::ast::CollectionSyntax {
    fn write(&self,w:&mut Input)->u64 {
        let decls=self.declarations.write(w);
        let ids=self.writes.iter().map(|(k,v)|{
            let fields=[k.write(w),v.write(w)]; w.row(186,0,&fields) as u32
        }).collect::<Vec<_>>();
        w.items.extend(ids);
        let writes=w.range(1,self.writes.len());
        let reads=self.reads.write(w);
        w.row(60,0,&[decls,writes,reads])
    }
    fn read(_:&Output,_:u64)->Self{unreachable!()}
}
'''
codec+=ids()+(syntax/'normalize/oracle/adapter/wire_io.rs').read_text()
(src/'fmt.rs').write_text('#![allow(dead_code,unused,missing_docs)]\n'+codec+(here/'fmt.rs').read_text())
(src/'fmt_slate.rs').write_text('#![allow(dead_code,missing_docs)]\n'+(here/'slate.rs').read_text()+'''
pub fn format_slate(src:&str)->Result<String,SyntaxError>{format_slate_in(src,true)}
pub(crate) fn format_slate_in(src:&str,normalize:bool)->Result<String,SyntaxError>{
    crate::fmt::drive(src,k::cs_format_slate(normalize).unwrap(), |_|Ok(()), |_|Ok(()))
}
''')
(src/'fmt_slate/origin.rs').unlink(missing_ok=True)
