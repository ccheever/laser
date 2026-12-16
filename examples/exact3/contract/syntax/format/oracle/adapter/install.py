"""Build a test overlay using the shared schema marshaller. No edits to the reference."""
from pathlib import Path
import os, sys, shutil, re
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
        let ids=std::collections::BTreeMap::from_iter(self.expressions.0.iter()).into_iter().map(|(id,v)|{
            let fields=[id.write(w),v.write(w)]; w.row(175,0,&fields) as u32
        }).collect::<Vec<_>>();
        w.items.extend(ids);
        let ranges=w.range(1,self.expressions.0.len());
        let expressions=w.row(17,0,&[ranges]);
        let collections=self.collections.write(w);
        let bag=self.vnext.write(w);
        w.row(16,0,&[extents,names,sources,margins,expressions,collections,bag])'''+codec[b:]
codec+='''
impl Wire for (Span,Span) {
    fn write(&self,w:&mut Input)->u64 {
        let fields=[self.0.write(w),self.1.write(w)];
        w.row(173,0,&fields)
    }
    fn read(_:&Output,_:u64)->Self{unreachable!()}
}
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
width=re.search(r'const CS_FMT_WIDTH: u32=(\d+)',(here.parents[1]/'layout.lsrk').read_text())[1]
(src/'fmt.rs').write_text('#![allow(dead_code,unused,missing_docs)]\n'+codec+(here/'fmt.rs').read_text().replace('K_WIDTH',width)+(here/'capture.rs').read_text())
(src/'fmt_slate.rs').write_text('#![allow(dead_code,missing_docs)]\n'+(here/'slate.rs').read_text()+'''
pub fn format_slate(src:&str)->Result<String,SyntaxError>{format_slate_in(src,true)}
pub(crate) fn format_slate_in(src:&str,normalize:bool)->Result<String,SyntaxError>{
    crate::fmt::drive(src,k::cs_format_slate(normalize).unwrap(), |_|Ok(()), |_|Ok(()))
}
''')
(src/'fmt_slate/origin.rs').unlink(missing_ok=True)

# Automatically cover every public forwarding method and the shared
# session driver. The fixture encoder belongs only to the test harness.
entries=[]
def intercept(m):
    name=m[1]
    entries.append(name)
    result={
        'semantic_eq':'true', 'rewrite_legacy':'src.to_owned()',
        'restore_errors':'()', 'authored_errors':'()', 'mark':'()',
    }.get(name,'Ok(src.to_owned())')
    return m[0]+'\n    if std::env::var("FMT_BYPASS").as_deref()==Ok("'+name+'"){return '+result+';}\n'
for filename,first in [('fmt.rs','use format_ffi as k;'),('fmt_slate.rs','use crate::{Span,SyntaxError};')]:
    p=src/filename
    s=p.read_text()
    start=s.index(first)
    stop=s.index('// Test-only conversions') if filename=='fmt.rs' else len(s)
    body=re.sub(r'^ *pub(?:\(crate\))? fn (\w+)[^{]*\{',intercept,s[start:stop],flags=re.M)
    s=s[:start]+body+s[stop:]
    if filename=='fmt.rs':
        for marker,name,result in [('let used=k::cs_fmt_layout','layout','src.to_owned()'),
                                    ('accepted=k::cs_fmt_same_tokens','tokens','Err(diagnostic(20).into())')]:
            assert s.count(marker)==1
            entries.append(name)
            s=s.replace(marker,'if std::env::var("FMT_BYPASS").as_deref()==Ok("'+name+'"){return '+result+';}\n    '+marker)
    p.write_text(s)
assert len(entries)==len(set(entries))
Path("entries.txt").write_text(''.join(e+'\n' for e in entries))
