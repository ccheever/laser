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
for source,target in (('loans','loans'),('bridge','bridge'),('view','projection')):
    shutil.copy(adapter/(source+'.rs'),src/(target+'.rs'))
with (src/'lib.rs').open('a') as f:
    f.write('\nmod loans;\nmod bridge;\nmod projection;\nmod static_words;\n')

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

bindings=[]
def body(name,code):
    bindings.append(p.stem+"."+name)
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
body("is_method","k::cs_is_method(crate::loans::vocabulary(name)).unwrap()")
body("method_form",'''let first=match args.first(){Some(crate::Expr::Ident(s,_))=>Some(s.as_str()),_=>None};
crate::loans::form(name,first,args.len())''')
body("argument",'''let i=u64::try_from(i).unwrap();\n#[allow(unexpected_cfgs)] let checked=cfg!(cs_checked);
crate::loans::single(name,false,|n|{
    assert!(!k::cs_argument_overflows(n,i,checked).unwrap(),"attempt to add with overflow");
    wire::text(80+n.len(),|dst|k::cs_argument(n,i,dst))
}).unwrap()''')
body("method_fix","crate::loans::single(name,false,|n|wire::text(640+2*n.len(),|dst|k::cs_method_fix(n,dst))).unwrap()")
body("refusal","wire::text(640,|dst|k::cs_refusal(crate::loans::vocabulary(name),dst))")
save()

p=src/'tool.rs'
s=p.read_text()
body("word","wire::word(|dst|k::cs_consequence_word(self as u32,dst))")
body("derive","crate::loans::derive(tool,clause)")
save()

p=src/'anatomy.rs'
s=p.read_text().split('\nfn walk(')[0].replace('use crate::ast::{Expr, Node};','use crate::ast::Node;')
const("PART",quoted(data("PART")))
const("SECTION",quoted(data("SECTION")))
body("is_empty","k::cs_anatomy_is_empty(self.parts.len().try_into().unwrap(),self.marks.len().try_into().unwrap()).unwrap()")
body("declared","crate::loans::declared(name,groups)")
body("written","crate::loans::single(name,false,|n|wire::text(n.len()+7,|dst|k::cs_anatomy_written(n,dst))).unwrap()")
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
if s.len()>crate::loans::PAGE {crate::loans::string(s)} else {wire::text(if number {350} else {s.len().max(1)},|dst|k::cs_param_text(number,bits,s.as_bytes(),dst)).unwrap()}''')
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
body("named","let i=k::cs_failure_named($call,crate::loans::vocabulary(word)).unwrap(); [$(Self::$kind),+].get(i as usize).copied()")
body("kind","wire::word(|dst|k::cs_step_kind(crate::transfer::step_tag(self),dst))")
body("failure_line",'''let (s,kind,times)=match self{
Self::FailCall{source,kind,times,..}=>(source.as_str(),*kind as u32,Some(*times)),
Self::FailFetch{prefix,kind,times,..}=>(prefix.as_str(),kind.map_or(u32::MAX,|k|k as u32),*times),
_=>("",u32::MAX,None)};
crate::loans::single(s,true,|part|wire::text(80+6*part.len(),|dst|k::cs_failure_line(crate::transfer::step_tag(self),part,kind,times.is_some(),times.unwrap_or(0),dst)))''')
save()

Path("bindings.txt").write_text("\n".join(bindings)+"\n")
