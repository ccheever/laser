"""Produce Rust wire conversions only for fields containing locations.
Keep original field order even when the Rust visitor uses another order.
"""
from project import types, pattern, here, re
from pathlib import Path
decls={name:(k,cases) for name,k,cases in types() if 13<=k<=109 or 132<=k<=145 or 156<=k<=165}
tuples={name:int(k) for k,name in re.findall(r'^// (\d+) (\(.*\))$',(here.parents[2]/'tree/schema.lsrk').read_text(),re.M)}
def keys(ty):
    return set(re.findall(r'\b\w+\b',ty))
live={'Span','ExpressionRanges'}
for _ in range(len(decls)):
    for name,(k,cases) in decls.items():
        if any(keys(t)&live for _,fs in cases for f,t in fs):live.add(name)
def pair(s):
    depth=0
    for i,c in enumerate(s):
        depth+=int(c in '(<')-int(c in ')>')
        if c==',' and depth==0:return s[:i],s[i+2:]
def generate(external=False):
    code=[(here/'bounds.rs').read_text(),(here/'locations.rs').read_text()]
    if external:
        code.append('''
impl Wire for Span{
 fn pack(&self,d:&mut Store)->u32{d.row(2,0,&[self.line,self.col,self.end_col,self.source_id,0])}
 fn apply(&mut self,_:&Store,_:u32){unreachable!()}
}''')
    for ty,k in tuples.items():
        if k in [172,173,182,183,184,185,201]:
            fields=ty[1:-1].split(', ')
            a=','.join(f'self.{i}.pack(d)' if keys(t)&live else 'NIL' for i,t in enumerate(fields))
            b=''.join(f'self.{i}.apply(d,d.field(id,{i}));' for i,t in enumerate(fields) if keys(t)&live)
            code.append(f'''impl Wire for {ty}{{
 fn pack(&self,d:&mut Store)->u32{{let a=[{a}]; d.row({k},0,&a)}}
 fn apply(&mut self,d:&Store,id:u32){{{b}}}
}}''')
        if k in [173,174,186,187,188,189,191,193]:
            key,val=pair(ty[1:-1])
            a='key.pack(d)' if key=='Span' else 'NIL'
            b='key.apply(d,d.field(pair,0));' if key=='Span' else ''
            code.append(f'''impl Wire for BTreeMap<{key},{val}>{{
 fn pack(&self,d:&mut Store)->u32{{
    let ids=self.iter().enumerate().map(|(i,(key,val))|{{
      let a=[{a},val.pack(d)];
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
      {b}
      val.apply(d,d.field(pair,1));
      // K sorted the entries and removed equal keys. Rust only appends,
      // and refuses any key that is not greater than the one before.
      if let Some((last,_))=self.last_key_value(){{assert!(*last<key,"K published an unsorted map")}}
      self.insert(key,val);
    }}
 }}
}}''')
    for ty,(k,cases) in decls.items():
        if ty not in live or k in (17,18,50,137) or external and k in [16,20,60]:continue
        enc=[];dec=[]
        for tag,(name,fs) in enumerate(cases):
            pat=pattern(name,fs).replace("SyntaxError{id,","SyntaxError{id:_,")
            a=','.join(f+'.pack(d)' if keys(t)&live else 'NIL' for f,t in fs)
            b=''.join(f'{f}.apply(d,d.field(id,{i}));' for i,(f,t) in enumerate(fs) if keys(t)&live)
            enc.append(f'{pat}=>{{let a=[{a}]; d.row({k},{tag},&a)}}')
            dec.append(f'{pat}=>{{{b}}}')
        code.append('impl Wire for '+ty+'{\n fn pack(&self,d:&mut Store)->u32{match self{\n'+',\n'.join(enc)+'}}\n fn apply(&mut self,d:&Store,id:u32){match self{\n'+',\n'.join(dec)+'}}\n}')
        if not external and k not in [87,88,90,92,93,94,95,96,97,98,99]:
            code.append('impl VisitSpans for '+ty+'{fn visit_spans(&mut self,f:&mut impl FnMut(&mut Span)){run(self,f)}}')
    return '\n'.join(code)
if __name__=='__main__': Path('locations.rs').write_text(generate(True))
