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
method('expr','arrow','self.via_k(5,self.pos)')
method('expr','record_expression','''let mut range=[0;2];
        let count=self.expression_ranges.len().try_into().expect("source expression limit");
        let id=syntax_ffi::cs_ex_occurrence(expr.expression_id().map_or(0,|v|v.get()),count,start.try_into().unwrap(),self.pos.try_into().unwrap(),&mut range).unwrap();
        assert_ne!(id,0,"source expression limit");
        let pair=(self.tokens[range[0] as usize].span,self.tokens[range[1] as usize].span);
        if id>count {
            self.expression_ranges.push(pair);
            expr.mark_expression(std::num::NonZeroU32::new(id).unwrap());
        } else {self.expression_ranges[id as usize-1]=pair;}
        #[cfg(test)] {self.expression_work+=1;}''')
method('vnext','apply_physical_unit','self.suffix(value)')
def retain(mod,names,extra=''):
    file=p/(mod+'.rs')
    s=file.read_text()
    methods=[]
    for name in names.split():
        i=s.index('    pub(super) fn '+name+'(')
        j=s.index('\n    }',i)+6
        methods.append(s[i:j])
    tests=s[s.index('#[cfg(test)]\nmod '):] if '#[cfg(test)]\nmod ' in s else ''
    file.write_text('use super::*;\n'+extra+"\nimpl Parser<'_>{\n"+'\n'.join(methods)+'\n}\n'+tests)
retain('expr','record_expression expr built arrow arrow_ahead arrow_params')
retain('enums','id_type parse_match_pattern is_enum_match_ahead')
replace(root/'parser.rs','mod bridge;','mod bridge;\nmod requests;')
shutil.copy(adapter/'requests.rs',p)
method('slate','eat_block_colon_newline','self.drive(5,&mut Default::default()).map(|_|())')
method('slate','slate_type_decl','''let mut r=requests::Reply::default();
        self.drive(1,&mut r)?;
        Ok(ShapeDecl{name:r.name,fields:r.fields,span:r.span})''')
method('slate','slate_enum_eq_decl','''let mut r=requests::Reply::default();
        self.drive(2,&mut r)?;
        Ok(EnumDecl{name:r.name,variants:r.variants,span:r.span})''')
method('slate','eat_tag_hash_id','''let mut r=requests::Reply{span:tag_span,..Default::default()};
        self.drive(3,&mut r)?;
        attrs.extend(r.attrs);
        Ok(r.span)''')
method('slate','parse_slate_style_when','''let mut r=requests::Reply{arg:owner.to_owned(),allow_expr,..Default::default()};
        self.drive(4,&mut r)?;
        out.extend(r.attrs);
        Ok(())''')
retain('slate','eat_block_colon eat_block_colon_newline slate_type_decl is_slate_enum_eq_ahead slate_enum_eq_decl eat_tag_hash_id parse_slate_style_when')
def drive(name,mode,init,result):
    if mode==21:
        method('vnext',name,'let mut r=requests::Reply{'+init+'..Default::default()}; let outcome=self.drive(21,&mut r); *children=r.body; out.extend(r.out); outcome.map(|_|())')
        return
    if mode==12:
        method('vnext',name,'let mut r=requests::Reply{'+init+'..Default::default()}; let outcome=self.drive(12,&mut r); *attrs=r.attrs; *positional=r.pos; outcome.map(|_|())')
        return
    method('vnext',name,'let mut r=requests::Reply{'+init+'..Default::default()};\n        self.drive('+str(mode)+',&mut r)?;\n        '+result)
replace(file,'use super::*;', 'use super::*;\nuse super::requests;')
drive('apply_optional_suffix',6,'span,ty:Some(ty),','Ok(r.ty.unwrap())')
drive('parse_optional_refinement',7,'target:Some(target),','Ok(r.refinement)')
drive('parse_enum_vocab',8,'name,span,','Ok(())')
drive('parse_action_type',9,'span,','Ok(r.ty.unwrap())')
drive('parse_component_inline_params',10,'name:comp_name.into(),','Ok(r.params)')
drive('parse_directional_member',11,'name:c.name.clone(),arg:kw.into(),','c.props.extend(r.params); Ok(())')
drive('parse_paren_element_args',12,'arg:tag.into(),attrs:std::mem::take(attrs),pos:std::mem::take(positional),','')
drive('parse_component_call_args',13,'','Ok(r.attrs)')
drive('skip_slashdash_node',14,'','r.child.unwrap()')
for index,name in enumerate('node_hole node_empty view_rest_let node_section node_with_style'.split()):
    drive(name,[15,16,17,19,20][index],'span,' if index==1 else '','out.extend(r.out); Ok(())')
drive('parse_view_let_header',18,'flag:in_braces,','Ok((r.name,r.value.unwrap(),r.span))')
drive('finalize_element',21,'span,arg:word,flag:paren_touching,attrs,pos:positional,body:std::mem::take(children),','')
method('vnext','wrap_for_empty','requests::wrap(list,each_node,empty_body,span)')
s=file.read_text()
a=s.index('pub(super) fn format_unit_number')
b=s.index('fn has_positional_slot')
extra='''use super::requests;
use crate::ast::vnext::{RefinementTarget,ScalarRefinement};
pub(super) fn canonical_html_tag(word:String)->String{
    let mut dst=vec![0;word.len()+8];
    let n=syntax_ffi::cs_p_canonical_html_tag(word.as_bytes(),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
'''+s[a:b].split('///')[0]
retain('vnext','at_slashdash skip_slashdash_node node_hole node_empty view_rest_let parse_action_type apply_optional_suffix parse_optional_refinement parse_enum_vocab apply_physical_unit parse_duration_expr parse_paren_element_args wrap_for_empty parse_view_let_header node_section node_with_style finalize_element parse_component_call_args parse_component_inline_params parse_directional_member',extra)
