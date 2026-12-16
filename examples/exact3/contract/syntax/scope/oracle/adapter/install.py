"""Generate field projections from the frozen schema in a scratch tree."""
import ast,json,os,sys,shutil
from pathlib import Path
here=Path(__file__).resolve().parent
walk=here.parents[2]/'walk/oracle/adapter'
sys.path.insert(0,str(walk))
from project import types,pattern
from locations import tuples,pair
root=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path("work/contract/syntax/src")
# All slots retain their schema position. Omitted payloads remain on the
# Rust side and cannot be observed by a scope query.
chosen={16,20,24,25,29,30,31,32,33,34,35,37,38,39,41,42,43,44,45,46,48,49,51,52,54,55,58,59,60,68,71,72,73,74,75,79,80,81,82,83,84,87,88,89,90,92,93,94,95,96,97,98,105,106,134,139,140,156,161,163}
seq={172,182,183,184,185,194,197}
maps={187,188,189,190,191,193}
live={n for n,k,_ in types() if k in chosen}|{'Span','bool','String','u32','f64'}|{name for name,k in tuples.items() if k in seq}
live.update('BTreeMap<'+name[1:-1]+'>' for name,k in tuples.items() if k in maps)
def include(t):
    if t.startswith(('Vec<','Box<','Option<')):return include(t.split('<',1)[1][:-1])
    return t in live
def wire():
    pre=(walk/'locations.rs').read_text().replace('struct Store {','struct Store {\n    bytes:Vec<u8>,capture:bool,parsed:HashMap<u32,Node>,screens:HashMap<u32,(Node,u32,u32)>,\n    spans:HashMap<u32,Span>,')
    out=['#![allow(unused_variables,dead_code,unused_imports,private_bounds)]\nuse crate::{ast::*,Span,ModuleDecl,PlatformWords,Sequence,SyntaxError,members::Members};', (walk/'bounds.rs').read_text(),pre,(here/'store.rs').read_text()]
    for ty,k in tuples.items():
        if k in seq:
            fs=ty[1:-1].split(', ')
            enc=','.join(f'self.{i}.pack(d)' for i,t in enumerate(fs))
            dec=''.join(f'self.{i}.apply(d,d.field(id,{i}));' for i,t in enumerate(fs))
            out.append(f'''impl Wire for {ty}{{
 fn pack(&self,d:&mut Store)->u32{{let a=[{enc}];d.row({k},0,&a)}}
 fn apply(&mut self,d:&Store,id:u32){{{dec}}}
}}''')
        if k in maps:
            key,val=pair(ty[1:-1])
            out.append(f'''impl Wire for BTreeMap<{key},{val}>{{
 fn pack(&self,d:&mut Store)->u32{{
   let ids=self.iter().enumerate().map(|(i,(key,val))|{{
      let a=[key.pack(d),val.pack(d)];
      let pair=d.row({k},0,&a);
      d.pairs.insert(pair,i);
      pair
   }}).collect();
   d.list(ids)
 }}
 fn apply(&mut self,d:&Store,id:u32){{
   let mut old=std::mem::take(self).into_iter().map(Some).collect::<Vec<_>>();
   for &pair in d.items(id){{
      let (mut key,mut val)=old[d.pairs[&pair]].take().unwrap();
      key.apply(d,d.field(pair,0));
      val.apply(d,d.field(pair,1));
      if let Some((last,_))=self.last_key_value(){{assert!(*last<key)}}
      self.insert(key,val);
   }}
 }}
}}''')
    for ty,k,cases in types():
        if k not in chosen:continue
        enc=[];dec=[]
        for tag,(name,fs) in enumerate(cases):
            pat=pattern(name,fs)
            pick=[include(t) and (k!=163 or tag==36) for f,t in fs]
            a=','.join(f+'.pack(d)' if y else 'NIL' for (f,t),y in zip(fs,pick))
            b=''.join(f'{f}.apply(d,d.field(id,{i}));' for i,((f,t),y) in enumerate(zip(fs,pick)) if y)
            keep='if d.capture {d.parsed.insert(key,self.clone());}' if k==54 else ''
            enc.append(f'{pat}=>{{let a=[{a}]; let key=d.row({k},{tag},&a);{keep}key}}')
            if name=='Node::Each':
                b="""if let Some((value,old,screen))=d.screens.get(&d.field(id,5)){
                    let mut item=value.clone();
                    if let Node::When{otherwise,..}=&mut item{
                        assert_eq!(d.field(*screen,3),*old);
                        *otherwise=std::mem::take(body);
                    }
                    *body=vec![item];
                    return;
                }"""+b
            dec.append(f'{pat}=>{{{b}}}')
        modify={38:'if let Self::Action(None,s)=self {if d.tag(id)==2 {*self=Self::Named(d.string(d.field(id,0)),*s);return;}}',58:'if let Self::Ident(_,s)=self {if d.tag(id)==1 {*self=Self::Str(d.string(d.field(id,0)),*s);return;}}'}.get(k,'')
        out.append('impl Wire for '+ty+'{\n fn pack(&self,d:&mut Store)->u32{match self{\n'+',\n'.join(enc)+'}}\n fn apply(&mut self,d:&Store,id:u32){'+modify+'match self{\n'+',\n'.join(dec)+'}}\n}')
    return '\n'.join(out)
def install():
    for name in ['lib.rs','lexer.rs','lex_raw.rs','clock.rs','scope.rs','scope/summary.rs','notfound.rs']:
        shutil.copyfile(root/name,dest/name)
    with (dest/'lib.rs').open('a') as f:f.write('\nmod sc_bridge;\n')
    code=wire()+'\n'+(here/'summary_bridge.rs').read_text()
    summary=(root/'scope/summary.rs').read_text()
    (dest/'scope/summary.rs').write_text(summary[:summary.index('/// Summarize')]+(here/'summary.rs').read_text()+summary[summary.index('#[cfg(test)]'):])
    for module in ['clock','notfound','scope']:
        file=here/(module+'.rs')
        if not file.exists():continue
        s=(root/(module+'.rs')).read_text()
        body=file.read_text()
        if module=='scope':
            header=s[:s.index('impl Kind')].replace('mod motion;','').replace('use motion::{literal_roles, split_top, Part};','')
            # Publish the immutable Rust ABI constant from the K spelling table.
            source=(here.parents[1]/'names.lsrk').read_text()
            words=ast.literal_eval(source.split('CS_SCOPE_STATUS: Slice[u8]=')[1].splitlines()[0])
            values=[]
            while words:
                length=words[0]
                values.append(words[1:length+1].decode())
                words=words[length+1:]
            before,rest=header.split('pub const STATUS_CALLS: &[&str] = &')
            old,after=rest.split(';',1)
            assert ast.literal_eval(old)==values
            header=before+'pub const STATUS_CALLS: &[&str] = &'+json.dumps(values)+';'+after
            body=header+s[s.index('/// A name another'):s.index('impl Scope')]+body
        if '#[cfg(test)]' in s:body+='\n'+s[s.index('#[cfg(test)]'):]
        (dest/(module+'.rs')).write_text(body)
        code+='\n'+(here/(module+'_bridge.rs')).read_text()
    (dest/'sc_bridge.rs').write_text(code)
if __name__=='__main__':install()
