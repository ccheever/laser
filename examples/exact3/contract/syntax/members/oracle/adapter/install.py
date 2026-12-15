"""Restore the reference in scratch and replace just the lane's bodies."""
from pathlib import Path
import os, shutil, re, ast, json, sys

adapter=Path(__file__).resolve().parent
sys.path.insert(0,str(adapter.parent))
from rows import project
src=Path("work/contract/syntax/src")
assert src.resolve().is_relative_to(Path(os.environ["TMPDIR"]).resolve())
shutil.copytree(Path(os.environ['RUST_TREE'])/"contract/syntax/src",src,dirs_exist_ok=True)
project(src,False)
for source,target in (('bridge','bridge'),('view','projection')):
    shutil.copy(adapter/(source+'.rs'),src/(target+'.rs'))
with (src/'lib.rs').open('a') as f:
    f.write('\nmod bridge;\nmod projection;\nmod static_words;\n')

# Only constant data may cross at build time. Static word returns
# look up the bytes the K function actually produced at run time.
group=adapter.parents[1]
k='\n'.join((group/p).read_text() for p in (group/'sources.txt').read_text().splitlines())
def data(name):
    return ast.literal_eval(re.search(r'^const CS_'+name+r': Slice\[u8\]=(.*)$',k,re.M)[1]).decode()
def words(name):
    return data(name).removesuffix('\0').split('\0')
def quoted(value):
    return json.dumps(value,ensure_ascii=False)
all_words=sum([words(key) for key in ['CONSEQUENCES','CALL_NAMES','FETCH_NAMES','STEP_KINDS']],[])
(src/"static_words.rs").write_text("pub(crate) const WORDS:&[&str]=&"+quoted(all_words)+";\n")

def body(name,code):
    global s
    start=s.index('{',s.index('pub fn '+name+'('))
    end=start+1
    depth=1
    while depth:
        depth+=(s[end]=='{')-(s[end]=='}')
        end+=1
    s=s[:start]+'{\n'+code+'\n}'+s[end:]
def const(name,value):
    global s
    a=s.index('=',s.index('pub const '+name+':'))
    b=s.index(';',a)
    s=s[:a]+'= '+value+s[b:]
def save():
    p.write_text(s+'\nuse crate::bridge as wire;\nuse members_ffi as k;\n')

p=src/'idioms.rs'
s=p.read_text()
const("NOW_REFUSED",quoted(data("NOW_REFUSED")))
const("METHODS",quoted(words("METHODS")))
s=s[:s.index('/// The method a misspelling')]+s[s.index('/// Why a list operation'):]
body("is_method","k::cs_is_method(name.as_bytes()).unwrap()")
body("method_form",'''let first=match args.first(){Some(crate::Expr::Ident(s,_))=>Some(s.as_bytes()),_=>None};
wire::text(128+2*name.len()+first.map_or(0,|s|s.len()),|dst|k::cs_method_form(name.as_bytes(),args.len().try_into().unwrap(),first.is_some(),first.unwrap_or_default(),dst)).unwrap()''')
body("argument","wire::text(80+name.len(),|dst|k::cs_argument(name.as_bytes(),i.try_into().expect(\"argument index exceeds u32\"),dst)).unwrap()")
body("method_fix","wire::text(640+2*name.len(),|dst|k::cs_method_fix(name.as_bytes(),dst)).unwrap()")
body("refusal","wire::text(640,|dst|k::cs_refusal(name.as_bytes(),dst))")
save()

p=src/'tool.rs'
s=p.read_text()
body("word","wire::word(|dst|k::cs_consequence_word(self as u32,dst))")
body("derive","wire::text(tool.len()+clause.len()+6,|dst|k::cs_tool_derive(tool.as_bytes(),clause.as_bytes(),dst)).unwrap()")
save()

p=src/'anatomy.rs'
s=p.read_text().split('\nfn walk(')[0].replace('use crate::ast::{Expr, Node};','use crate::ast::Node;')
const("PART",quoted(data("PART")))
const("SECTION",quoted(data("SECTION")))
body("is_empty","k::cs_anatomy_is_empty(self.parts.len().try_into().unwrap(),self.marks.len().try_into().unwrap()).unwrap()")
body("declared",'''let mut text=vec![];
let ends=groups.iter().map(|g|{text.extend(g.as_bytes());u32::try_from(text.len()).unwrap()}).collect::<Vec<_>>();
wire::text(name.len()+text.len()+ends.len()+2,|dst|k::cs_anatomy_declared(name.as_bytes(),&text,&ends,dst)).unwrap()''')
body("written","wire::text(name.len()+7,|dst|k::cs_anatomy_written(name.as_bytes(),dst)).unwrap()")
body("take_marks","wire::marks(view)")
save()

p=src/'members.rs'
s=p.read_text()
body("after","crate::bridge::after(c)")
body("declared","crate::bridge::names(c)")
body("splice","crate::bridge::splice(host,at,block)")
p.write_text(s)

p=src/'sequence.rs'
s=p.read_text()
body("option","wire::lookup(name,self.options.iter().map(|(s,e,_)|(s.as_str(),e)),k::cs_sequence_option)")
save()

p=src/'params.rs'
s=p.read_text()
const("ATTRIBUTES",quoted(words("ATTRIBUTES")))
body("attr","wire::lookup(name,self.attrs.iter().map(|a|(a.name.as_str(),&a.value)),k::cs_param_attr)")
body("text",'''let (number,bits,s)=match self{Self::Str(s)=>(false,0,s.as_str()),Self::Number(n)=>(true,n.to_bits(),"")};
wire::text(350+s.len(),|dst|k::cs_param_text(number,bits,s.as_bytes(),dst)).unwrap()''')
save()

p=src/'test_steps.rs'
s=p.read_text()
s=s[:s.index("macro_rules! concat_words")]+s[s.index("failure_words!(FetchFailure"):]
s=s.replace("($name:ident {","($call:literal,$words:literal,$name:ident {").replace("concat_words!($($word),+)","$words")
for name,flag in [('Fetch','false'),('Call','true')]:
    a='failure_words!('+name+'Failure'
    s=s.replace(a,'failure_words!('+flag+','+quoted(data(name.upper()+'_WORDS'))+','+name+'Failure')
const("KINDS","&"+quoted(words("STEP_KINDS")))
body("word","wire::word(|dst|k::cs_failure_word($call,self as u32,dst))")
body("named","let i=k::cs_failure_named($call,word.as_bytes()).unwrap(); [$(Self::$kind),+].get(i as usize).copied()")
body("kind","wire::word(|dst|k::cs_step_kind(crate::transfer::step_tag(self),dst))")
body("failure_line",'''let (s,kind,times)=match self{
Self::FailCall{source,kind,times,..}=>(source.as_str(),*kind as u32,Some(*times)),
Self::FailFetch{prefix,kind,times,..}=>(prefix.as_str(),kind.map_or(u32::MAX,|k|k as u32),*times),
_=>("",u32::MAX,None)};
wire::text(80+6*s.len(),|dst|k::cs_failure_line(crate::transfer::step_tag(self),s.as_bytes(),kind,times.is_some(),times.unwrap_or(0),dst))''')
save()
