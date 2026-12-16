"""Generate shared and unique Rust loan conversions from shared.lsrk.
Only the root and its type layout determine the representation. Child
relationships, selection and order are evaluated in the K consumer.
"""
from pathlib import Path
import re
here=Path(__file__).resolve().parent
schema=(here.parents[2]/"shared.lsrk").read_text()
def fields(args):
    depth=0
    start=0
    for i,c in enumerate(args+','):
        depth+=int(c in '(<[')-int(c in ')>]')
        if args and c==',' and depth==0:
            yield args[start:i].strip().split(' ',1)
            start=i+1
def types():
    for form,name,key,body in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',schema,re.M):
        cases=[]
        if form=="record":
            fs=[]
            for line in body.splitlines():
                field,value=line.strip().split(': ',1)
                fs.append((field.rstrip('_'),value.split('  // ')[-1]))
            cases.append((name,fs))
        else:
            for line in body.splitlines():
                tag,_,sig=line.strip().partition("  // ")
                cases.append((name+'::'+tag,list(fields(sig))))
        yield name,int(key),cases
def pattern(name,fs):
    if not fs:return name
    if fs[0][0]=='arg0':return name+'('+','.join(f for f,t in fs)+')'
    return name+'{'+','.join(f for f,t in fs)+'}'

def loan(f,t,mut):
    if t.startswith('Option<'):
        return f'{f}.as_ref().map_or(NIL,|v|{loan("v",t[7:-1],mut)})' if t=='Option<String>' else f'{f}.as_{mut or "ref"}().map_or(NIL,|v|{loan("v",t[7:-1],mut)})'
    if t.startswith('Box<'):return loan(f,t[4:-1],mut)
    if t=='String':return f'self.d.word({f})'
    if t=='Vec<String>':return f'self.d.params({f})'
    if t=='Vec<Node>':return f'self.nodes({f})'
    if t=='(String, Vec<Node>)':return '{let name=self.d.word(&'+f+'.0);let body=self.nodes(&'+mut+' '+f+'.1); self.d.row(185,0,&[name,body])}'
    if t.startswith('Vec<'):
        return '{let ids='+f+'.iter'+('_mut' if mut else '')+'().map(|v|'+loan('v',t[4:-1],mut)+').collect(); self.d.list(ids)}'
    if t=='MatchPattern':return f'self.d.pattern({f})'
    if t in ['Expr','OutcomeSubject','ViewMatchArm','Attr','TemplatePart','EnumMatchArm']:
        return 'self.'+t.lower()+'('+f+')'
    return 'NIL'

def project():
    output=[(here/'bounds.rs').read_text(),(here/'loans.rs').read_text()]
    for mut,struct in [('','Shared'),('mut','Unique')]:
        it='iter_mut' if mut else 'iter'
        output.append(f"""
#[derive(Default)]
struct {struct}<'a>{{
    d:Doc<'a>,
    lists:std::collections::BTreeMap<u32,&'a {mut} [Node]>,
    exprs:std::collections::BTreeMap<u32,&'a {mut} Expr>,
    nodes:std::collections::BTreeMap<u32,&'a {mut} Node>,
    deep:bool,
    pending_nodes:Vec<(u32,&'a {mut} Node)>,
    pending_exprs:Vec<(u32,&'a {mut} Expr)>,
}}
impl<'a> {struct}<'a>{{
    fn nodes(&mut self, ns:&'a {mut} [Node])->u32{{""")
        if not mut:output.append('if self.deep {let ids=ns.iter().map(|n|{let id=self.d.reserve();self.pending_nodes.push((id,n));id}).collect();let id=self.d.list(ids);self.lists.insert(id,ns);return id;}')
        output.append(f"""let ids=ns.{it}().map(|n|{{let id=self.d.row(54,0,&[]);self.nodes.insert(id,n);id}}).collect(); self.d.list(ids)""" if mut=='' else 'let id=self.d.list(vec![]); self.lists.insert(id,ns);id')
        if not mut:
            output[-1]=output[-1].replace('self.d.list(ids)','{let id=self.d.list(ids); self.lists.insert(id,ns);id}')
        output.append("}")
        for ty,k,cases in types():
            if k not in (54,55,58,59,79,81,82):continue
            if ty=='Expr':
                output.append(f"fn expr(&mut self, e:&'a {mut} Expr)->u32{{")
                if not mut:output.append('if self.deep{let id=self.d.reserve();self.pending_exprs.push((id,e));return id}')
                output.append('let id=self.d.row(58,0,&[]); self.exprs.insert(id,e);id}')
            method='rootexpr' if ty=='Expr' else ty.lower()
            if not mut:
                # A reserved row is filled in place; NIL appends a new row.
                output.append(f"fn {method}(&mut self, x:&'a {ty})->u32{{self.{method}_at(x,NIL)}}")
                output.append(f"fn {method}_at(&mut self, x:&'a {ty}, at:u32)->u32{{let id=match x{{")
            else:
                output.append(f"fn {method}(&mut self, x:&'a {mut} {ty})->u32{{let id=match x{{")
            for tag,(name,fs) in enumerate(cases):
                items=','.join(loan(f,t,mut) for f,t in fs)
                put=('self.d.put(at,' if not mut else 'self.d.row(')+str(k)+','+str(tag)+',&a)'
                output.append(pattern(name,fs)+'=>{let a=['+items+'];'+put+'},')
            output.append('};')
            if not mut and ty in ('Node','Expr'):output.append('self.'+ty.lower()+'s.insert(id,x);')
            output.append('id}')
        if not mut:
            # Fill reserved rows from an explicit work list: a chain of any
            # depth projects in constant Rust stack, as Rust's walk iterates.
            output.append("""fn drain(&mut self){loop{
 if let Some((id,n))=self.pending_nodes.pop(){self.node_at(n,id);continue}
 if let Some((id,e))=self.pending_exprs.pop(){self.rootexpr_at(e,id);continue}
 break}}
fn deep_nodes(&mut self, ns:&'a [Node])->u32{self.deep=true;let id=self.nodes(ns);self.drain();id}
fn deep_expr(&mut self, e:&'a Expr)->u32{self.deep=true;let id=self.rootexpr(e);self.drain();id}""")
        output.append('}')
    return '\n'.join(output)
if __name__=='__main__': Path('loans.rs').write_text(project())
