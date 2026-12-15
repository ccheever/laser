"""Expose private functions verbatim to the vector driver, leaving the tree untouched."""
import re
from pathlib import Path

def prepare(tree,work):
    src=tree/'contract/lower/src'
    def read(name):return (src/(name+'.rs')).read_text()
    def items(name,*items):
        text=read(name)
        return '\n'.join(re.search(r'(?ms)^(?:pub(?:\(crate\))? )?(?:fn|enum) '+item+r'\b.*?^}',text)[0] for item in items)
    def inputs(name):
        text=read(name).split('#[cfg(test)]')[-1]
        text=re.sub(r'(?m)^\s*//.*$', '', text)
        text=text.replace("""'"'""","'q'")
        return re.findall(r'"(?:[^"\\]|\\.)*"',text)
    def emit(name,code):
        (work/(name+'.rs')).write_text(code+'\n')
    emit('word', 'use contract_lower::params::PREFIX;\n'+items('params/rewrite','found','written','param_words')+
         '\n'+re.search(r'(?ms)^struct At .*?^};',read('params/rewrite'))[0]+
         '\nuse contract_syntax::Span;'+
         '\nconst INPUTS:&[&str]=&['+','.join(inputs('params/rewrite'))+'];')
    owners=read('params/rewrite')
    emit('classes', 'use contract_syntax::{Expr,TemplatePart,Span}; use contract_lower::LowerError;\n'+items('params/rewrite','sourced','source','symbolic','scoped')+
        '\nfn grouped(classes:Vec<Vec<String>>)->Vec<(String,Vec<usize>)>{\n'+
        owners[owners.index('    let mut out: Vec<(String, Vec<usize>)>'):owners.index('\n}',owners.index('fn owners('))+2].replace('file.components.iter()','classes.into_iter()').replace('let mut named = Vec::new();','let named = c;').replace('classes(&c.view, &mut named);',''))
    traversal=items('motion','rewrite')
    emit('timing_k',traversal[:traversal.index('        Expr::Template')]+'        Expr::Template(parts,span)=>template(parts,*span,tokens,sites),\n'+traversal[traversal.index('        Expr::Ternary'):])
    emit('timing','use contract_syntax::{Expr,TemplatePart,Span}; type Named=Vec<(Span,Vec<String>)>;\n'+items('motion','row','text','layout_property_refusal','rewrite','folded','helper_literal')+
         '\nconst INPUTS:&[&str]=&['+','.join(inputs('motion'))+'];')
    emit('role','use exact_kernel_style::style::roles;\n'+items('theme','role_named'))
    emit('ref','use contract_syntax::Attr; use crate::{LowerError,Span}; use exact_forma as forma;\n'+items('var_tokens','refusal','kind_words'))
    emit('vars','use contract_syntax::TemplatePart;\n'+items('var_tokens','completed','Why','Found','call_name','host_property','reads_owner','calls','close','text')+
         '\nconst INPUTS:&[&str]=&['+','.join(inputs('var_tokens'))+'];')
    v=(work/'vars.rs').read_text()
    emit('vars',v.replace('enum Why {','#[derive(Debug,PartialEq)] enum Why {'))
    vectors=(Path(__file__).parent/'vectors.rs').read_text()
    emit('token',vectors[vectors.index('fn token('):vectors.index('fn indices(')])
    emit('scale', '''use exact_kernel_style::style::{scale,metrics::Column};
    struct LowerCx { scale_declared: Vec<String> }
    '''+re.search(r'(?ms)^pub\(crate\) const UNFOLDED: .*?;',read('scale'))[0]+'\n'+items('scale','declare','values','px','sizes','columns','shadow_columns','unfolded','refusal','ranged','by_column','expanded','place')+
         '\nuse exact_forma as forma;\n'+(Path(__file__).parent/'adapter/columns.rs').read_text().split('fn request(')[0])
