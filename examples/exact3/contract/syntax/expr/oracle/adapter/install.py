"""Install boundary conversions in a fresh scratch copy. Never edit tests."""
from pathlib import Path
import os,shutil,re
adapter=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE'])
assert Path.cwd().is_relative_to(Path(os.environ['TMPDIR']).resolve())
work=Path('work')
if not work.exists():
    shutil.copytree(tree,work,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
root=work/'contract/syntax/src'
shutil.copytree(tree/'contract/syntax/src',root,dirs_exist_ok=True)
p=root/'parser'
def replace(file,a,b):
    s=file.read_text()
    assert s.count(a)==1,a
    file.write_text(s.replace(a,b))
def method(mod,fn,body):
    file=p/(mod+'.rs')
    s=file.read_text()
    i=s.index('{',s.index('fn '+fn+'('))+1
    j=s.index('\n    }',i)
    file.write_text(s[:i]+'\n        '+body+s[j:])
replace(root/'parser.rs','mod expr;', 'mod expr;\nmod pack;\nmod bridge;')
replace(root/'parser.rs',"struct Parser<'src> {","struct Parser<'src> {\n    stream: std::cell::OnceCell<bridge::Stream>,")
replace(p/'migration.rs','            source: "",','            source: "",\n            stream: Default::default(),')
shutil.copy(adapter/'pack.rs',p)
shutil.copy('decode.rs',p)
ids=(adapter/'errors.tsv').read_text().splitlines()
errors='fn refusal(status:u32)->&\'static str {match status{\n'+''.join(f'{k}=>"{v}",\n' for k,v in (row.split() for row in ids))+'_=>panic!("unknown status {status}")}}'
(p/'bridge.rs').write_text((adapter/'read.rs').read_text()+errors)
method('expr','expr','self.via_k(0,self.pos)')
method('expr','arrow_params','self.via_k(4,self.pos)')
method('expr','built','''let mut msg=[0;160];
        let r=syntax_ffi::cs_ex_bound(self.depth,below.try_into().unwrap(),false,&mut msg).unwrap();
        self.last=r.value as usize;
        if r.status==0 {Ok(())}else{Err(SyntaxError{id:"syntax-expression-depth",span,message:String::from_utf8(msg[..r.status as usize].to_vec()).unwrap()})}''')
method('enums','parse_match_pattern','let i=self.tokens[..=self.pos].iter().rposition(|t|t.span==arm_span).unwrap(); self.via_k(1,i)')
method('enums','id_type','self.via_k(2,self.pos-1)')
method('vnext','parse_duration_expr','self.via_k(3,self.pos)')
for n,(module,fn) in enumerate([('expr','arrow_ahead'),('enums','is_enum_match_ahead'),('slate','is_slate_enum_eq_ahead'),('vnext','at_slashdash'),('slate','eat_block_colon')]):
    method(module,fn, f'self.look({n})' if n<4 else 'let yes=self.look(4);self.pos+=yes as usize;yes')
file=p/'vnext.rs'
s=file.read_text()
a=s.index('{',s.index('fn format_unit_number('))
b=s.index('\n}',a)
file.write_text(s[:a]+'''{
    let mut dst=[0;350];
    let n=syntax_ffi::cs_ex_format(n.to_bits(),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()'''+s[b:])
