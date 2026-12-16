"""Substitute forwarding bodies only in scratch, preserving the test sources."""
import os,re,shutil
from pathlib import Path
root=Path(os.environ['RUST_TREE'])
s=Path(os.environ['S'])
src=root/'location/src'
# Recreate the disposable overlay, without copying caches or the checkout's Git metadata.
if (s/'overlay').exists():
    shutil.rmtree(s/'overlay')
def exclude(directory, names):
    return {name for name in names if name=='.git' or
            (Path(directory)==root and name=='target') or
            Path(directory)/name==Path(os.environ['CARGO_TARGET_DIR'])}
shutil.copytree(root, s/'overlay', ignore=exclude, symlinks=True)
out=s/'overlay/location/src'
here=Path(__file__).parent
def read(m):return (src/(m+'.rs')).read_text()
def write(m,t):
    (out/(m+'.rs')).write_text(t)
    orig=read(m)
    if '#[cfg(test)]' in orig and m!='lib':
        assert t.endswith(orig[orig.index('#[cfg(test)]'):]),m
def sub(t,marker,body):
    assert marker in t,marker
    marker=marker.lstrip()
    start=t.index('{',t.index(marker))
    indent=t[t.rfind('\n',0,t.index(marker))+1:t.index(marker)]
    indent=indent[:len(indent)-len(indent.lstrip())]
    end=t.index('\n'+indent+'}',start)
    return t[:start+1]+'\n'+indent+'    '+body+t[end:]
def replacements(m,changes):
    t=read(m)
    for marker,body in changes.items():t=sub(t,marker,body)
    return t
write('lib',read('lib')+'\nmod bridge;\n')
# A separate test binary, so the original suites keep their counts.
shutil.copyfile(here/'reason_serde.rs',s/'overlay/location/tests/k_reason_serde.rs')
shutil.copyfile(here/'bridge.rs',out/'bridge.rs')
shutil.copyfile(here/'frames.rs',out/'frames.rs')
# Refusal::fix is &'static str. Intern only constants present in the K source.
keys=set(re.findall(r'b"([^"\\\n]*)"',(s/'location.lsrk').read_text()))
(out/'fixes.rs').write_text("fn fix(s:&str)->&'static str {match s {\n"+''.join(f'"{k}"=>"{k}",\n' for k in sorted(keys))+'_=>panic!("unknown K diagnostic {s}"),}}')
t=read('url')
write('url',(here/'url.rs').read_text()+t[t.index('#[cfg(test)]'):])
t=replacements('model',{
 '    pub fn new(mut values:':'Self(crate::bridge::sorted(values).into())',
 'pub fn same_identity(':'crate::bridge::run(58,&crate::bridge::tree(self),&crate::bridge::tree(other),"").unwrap().1!=0',
 'pub(crate) fn identifier(':'crate::bridge::call(79,s.as_bytes(),"").unwrap().1!=0',
 'pub fn check_path_patterns(':
 '''let cfg=rows.iter().map(|r|format!("{}|{}|{}",crate::bridge::field(r.name),crate::bridge::field(r.pattern),crate::bridge::defs(r.params))).collect::<Vec<_>>().join("\\n");
    crate::bridge::call(65,&[],&cfg).map(|_|())''',
 '    fn checked(':
 '''index.config=crate::bridge::config(rows,&index.pages);
        let r=crate::bridge::call(66,&[],&index.config)?;
        #[cfg(debug_assertions)] {index.validation_visits=r.0[21] as usize;}
        Ok(Self{rows,index:Arc::new(index)})''',
 '    pub fn row(':'let i=crate::bridge::call(77,name.as_bytes(),self.config())?.1;Ok(&self.rows[i])',
 '    pub fn destination(\n':
 '''let d=Destination{route:route.into(),params};
        let r=crate::bridge::call(56,&crate::bridge::dest(&d),self.config())?;Ok(r.dest(r.1))''',
 '    pub fn location(\n':
 '''let v=Location{destination,context,outlets,fragment:None};
        let r=crate::bridge::call(57,&crate::bridge::tree(&v),self.config())?;Ok(r.tree(r.1))''',
 '    pub fn validate(':'crate::bridge::call(63,&crate::bridge::tree(value),self.config()).map(|_|())',
})
derive='#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\npub enum Reason'
assert t.count(derive)==1
t=t.replace(derive,'#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Reason')
t=t.replace("struct RouteIndex<'a> {","struct RouteIndex<'a> {\n    config:String,").replace('pub struct StaticPages(Arc','pub struct StaticPages(pub(crate) Arc')
t=t.replace("    pub fn rows(&self)",'''    pub(crate) fn config(&self)->&str {&self.index.config}
    pub(crate) fn record(&self,_r:&crate::bridge::Reply) {
        #[cfg(debug_assertions)]
        if let Some(n)=&self.index.lookup_visits{n.fetch_add(_r.0[22] as usize,core::sync::atomic::Ordering::Relaxed);}
    }
    pub fn rows(&self)''')
write('model',t)
t=replacements('declared',{
 'pub fn canonical_resolved(':
 '''let cfg=crate::bridge::declared(rows,params,queries,typed_params,redirects,&[]);
    crate::bridge::call(if raw.is_none(){26}else if allow_fragment{27}else{28},raw.unwrap_or("").as_bytes(),&cfg).map(|r|r.string())''',
 'pub fn canonical(\n':
 '''let cfg=crate::bridge::declared(rows,params,queries,&[],&[],&[]);
    crate::bridge::call(if raw.is_none(){26}else{25},raw.unwrap_or("").as_bytes(),&cfg).map(|r|r.string())''',
 'pub fn match_route_names(':
 '''let cfg=crate::bridge::declared(rows,params,queries,&[],&[],&[]);
    let raw=addresses.iter().map(|s|crate::bridge::field(s)).collect::<Vec<_>>().join("\\n");
    crate::bridge::call(29,raw.as_bytes(),&cfg).map(|r|r.names())''',
 'pub fn undeclared(':'crate::bridge::call(78,&[],"").err().unwrap()'
})
write('declared',t)
write('entity',replacements('entity',{
 'fn canonical_entity_key_inner(':
 '''let cfg=crate::bridge::declared(rows,params,queries,typed_params,redirects,policies);
    let op=policy_override.map_or(31,|p|33+p as u32);
    crate::bridge::run(op,raw.as_bytes(),webpage_origin.unwrap_or("").as_bytes(),&cfg).map(|r|(r.1!=0).then(||r.string()))'''
}))
write('restore',replacements('restore',{
 '    pub fn serialize(':'crate::bridge::call(60,&crate::bridge::tree(self),routes.config()).map(|r|r.bytes(r.1))',
 '    pub fn restore(':'crate::bridge::call(55,bytes,self.config()).map(|r|r.tree(r.1))'
}))
t=replacements('projection',{
 '    pub fn declared_chain(':'crate::bridge::call(59,&crate::bridge::tree(value),self.config()).map(|r|r.chain())',
 '    pub fn project(':'crate::bridge::call(80+width as u32,&crate::bridge::tree(value),self.config()).map(|r|r.projection())',
 '    pub fn cold_back(':'crate::bridge::call(82+width as u32,&crate::bridge::tree(value),self.config()).map(|r|r.projection())',
 '    pub fn active(':
 '''let action=self.action();if action&4==0{return None}
        let panes=if action&3==1{&self.columns}else{&self.modals};
        panes.last()?.stack.last()''',
 '    pub fn pop(':
 '''let action=self.action();if action==0{return None}
        let panes=if action&3==1{&mut self.columns}else{&mut self.modals};
        let removed=if action&4!=0{panes.last_mut()?.stack.pop()}else{None};
        if action&8!=0{panes.pop();} removed'''
})
write('projection',t+'''
impl Projection {
    fn action(&self)->u32{
        let len=|v:&Vec<Pane>|v.last().map_or(0,|p|p.stack.len() as u32);
        loc_k::loc_stack(self.columns.len() as u32,self.modals.len() as u32,len(&self.columns),len(&self.modals)).unwrap()
    }
}
''')
write('redirect',replacements('redirect',{
 '    pub fn new(':
 '''let cfg=routes.config().to_owned()+&crate::bridge::redirects(rules);
        crate::bridge::call(75,&[],&cfg)?;Ok(Self{routes,rules})''',
 '    pub fn resolve(':
 '''let cfg=self.routes.config().to_owned()+&crate::bridge::redirects(self.rules);
        let r=crate::bridge::call(76,raw.as_bytes(),&cfg)?;
        self.routes.record(&r);
        Ok(ResolvedRedirect{url:r.string(),location:r.tree(r.0[19] as usize),redirected:r.0[8]!=0,status:(r.0[8]!=0).then_some(r.0[8] as u16)})''',
 '    pub fn rewrite(':
 '''let cfg=crate::bridge::redirects(rules);
        let mut r=crate::bridge::call(52,raw.as_bytes(),&cfg)?;
        if r.0[27]==4{
            let mut answer=vec![];
            crate::bridge::text(&mut answer,pattern(&r.text(r.0[28] as usize))?);
            r=crate::bridge::run(52,raw.as_bytes(),&answer,&cfg)?;
        }
        Ok((r.string(),(r.0[8]!=0).then_some(r.0[8] as u16)))'''
}))
write('codec',replacements('codec',{
 '    fn encode(&self,':'crate::bridge::invoke(self,table,64,&crate::bridge::tree(value)).map(|r|r.string())',
 '    fn parse(&self,':'let r=crate::bridge::invoke(self,table,50,url.as_bytes())?;table.record(&r);Ok(r.tree(r.1))',
 '    fn write(&self, _table':'crate::bridge::call(68,&crate::bridge::wire(&w),"").map(|r|r.string())',
 '    fn read(&self, _table':'crate::bridge::call(67,url.as_bytes(),"").map(|r|r.wire(r.1))',
 'pub(crate) fn encode_destination(':
 '''let r=crate::bridge::call(72,&crate::bridge::dest(d),table.config())?;
    let w=r.wire(r.1); Ok((w.path,w.query))''',
 'pub(crate) fn decode_destination(':
 '''let w=Wire{path:path.into(),query,..Default::default()};
    let r=crate::bridge::call(71,&crate::bridge::wire(&w),table.config())?;
    table.record(&r);Ok(r.dest(r.1))''',
 'pub(crate) fn join_query(':
 '''let w=Wire{path:path.into(),query,..Default::default()};
    crate::bridge::call(70,&crate::bridge::wire(&w),"").unwrap().string()''',
 'pub(crate) fn split_query(':
 '''let r=crate::bridge::call(69,url.as_bytes(),"")?;
    let w=r.wire(r.1);Ok((w.path,w.query))''',
 'pub fn web_entry_query(':
 '''let mut replies=vec![];
    loop{
        let r=crate::bridge::run(51,url.as_bytes(),&replies,"")?;
        if r.0[27]==0{return Ok(r.string())}
        replies.push(declared(&r.text(r.0[28] as usize)) as u8);
    }''',
 'pub(crate) fn escape(':'crate::bridge::esc(value)',
 'pub(crate) fn unescape(':'crate::bridge::call(74,value.as_bytes(),"").map(|r|r.string())',
 '    pub fn unmatched_url(':'crate::bridge::call(30,url.as_bytes(),self.config()).map(|r|r.string())',
 '    pub fn open(':'let r=crate::bridge::call(53,url.as_bytes(),self.config())?;self.record(&r);Ok(r.tree(r.1))',
 '    pub fn open_with_fragment(':'let r=crate::bridge::call(54,url.as_bytes(),self.config())?;self.record(&r);Ok(r.tree(r.1))',
 '    pub fn url(':'crate::bridge::call(61,&crate::bridge::tree(value),self.config()).map(|r|r.string())',
 '    pub fn url_with_fragment(':'crate::bridge::call(62,&crate::bridge::tree(value),self.config()).map(|r|r.string())',
}))
# Only production bodies may change. Guard the actual sources exercised below.
for folder in ('location/src/trial', 'location/tests', 'route'):
    for reference in (root/folder).rglob('*.rs'):
        relative = reference.relative_to(root)
        if reference.read_bytes() != (s/'overlay'/relative).read_bytes():
            raise RuntimeError(f'changed test or dependent source: {relative}')
for reference in src.glob('*_tests.rs'):
    if reference.read_bytes() != (out/reference.name).read_bytes():
        raise RuntimeError(f'changed test: {reference.name}')
