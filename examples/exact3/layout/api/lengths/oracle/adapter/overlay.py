"""Only the scratch package is modified. Tests stay byte-identical."""
import json, os, sys, shutil, subprocess
from pathlib import Path
here=Path(__file__).resolve().parent
group=here.parents[1]
sys.path.insert(0,str(group.parent/'oracle'))
import workspace as ws
ws.OUT=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'layout-lengths'
ws.OUT.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(ws.OUT)
out=ws.OUT

def prepare(observe, same_libraries=False):
    name='capture' if observe else 'adapter'
    cached=out/name
    reuse=(observe or same_libraries) and (cached/'layout/api/src/lengths_bridge.rs').exists()
    work=ws.mirror(name+'-stage' if reuse else name)
    src=work/'layout/api/src'
    with (src/'lib.rs').open('a') as f:f.write('\nmod lengths_bridge;\n')
    bridge=(here/'bridge.rs').read_text()+(here/('observe.rs' if observe else 'call.rs')).read_text()
    (src/'lengths_bridge.rs').write_text(bridge)
    def load(module):
        nonlocal path,text,original
        path=src/(module+'.rs')
        original=text=path.read_text()
        text=text.replace('pub const fn','pub fn')
    def save():
        if '#[cfg(test)]\nmod tests' in original:
            assert text.split('#[cfg(test)]\nmod tests')[-1]==original.split('#[cfg(test)]\nmod tests')[-1]
        path.write_text(text+'\nuse crate::lengths_bridge as k;\n')
    def patch(name,body,request='',answer='',start=0,pre='',post=''):
        nonlocal text
        if observe:
            if not request:return
            before='let input='+request+';'+pre+'let reply=(||{'
            after='})();'+post+'let output='+answer+';k::record(&input,&output);reply'
            text=ws.method(text,name,before,after,start=start)
        else:
            prefix='let input='+request+';let d=k::call(&input);' if request else ''
            text=ws.method(text,name,body=prefix+body,start=start)
    path=text=original=None
    load('percentage')
    for field in ['coeff_lo','coeff_hi','exponent']:
        text=text.replace('    '+field+':','    pub(crate) '+field+':',1)
    if observe:
        patch('from_str','', '{let mut a=vec![1];a.extend(value.bytes().map(u32::from));a}',
              '''match reply{Ok(p)=>{let mut a=vec![0];a.extend(k::percent(p));a},Err(e)=>vec![match e{"percentage exponent"=>1,"percentage number"=>2,_=>3},0,0,0]}''')
    else:
        text=text[:text.index('impl AuthoredPercentage {')]+text[text.index('impl FromStr'):]
        patch('from_str','''let mut d=[0;3];match lengths_k::la_lengths_parse(value.as_bytes(),&mut d).unwrap(){
          0=>Ok(k::decimal(&d)),1=>Err("percentage exponent"),2=>Err("percentage number"),3=>Err("percentage precision"),_=>unreachable!()}''')
        z='AuthoredPercentage::default()'
        patch('from_basis_points',f'k::decimal(&k::arithmetic({z},LayoutUnit::from_raw(basis_points),0,{z})[16..])')
        patch('fraction','k::float(&k::number(self)[6..])')
        patch('is_zero','k::number(self)[8]!=0')
        patch('checked_add','let d=k::arithmetic(self,LayoutUnit::ZERO,0,other);(d[9]!=0).then(||k::decimal(&d[10..]))')
        patch('negated','k::decimal(&k::number(self)[13..])')
        patch('sum_against',f'let d=k::arithmetic(self,basis,count,{z});((k::wide(&d) as i128)|((k::wide(&d[2..]) as i128)<<64), k::float(&d[4..]))')
        patch('raw_units',f'k::float(&k::arithmetic(self,basis,1,{z})[20..])')
        patch('against',f'k::unit(k::arithmetic(self,basis,1,{z})[19])')
    save()
    load('style/resolve')
    text=text.replace('fn resolve_lengths<const N: usize>(', 'fn resolve_lengths(')
    patch('resolve_lengths','k::check(d[0])?;Ok(core::array::from_fn(|i|k::optional(&d[1+2*i..])))','k::lengths(values,bases,calc)','k::resolved(reply)')
    text=text.replace('fn resolve_lengths(', 'fn resolve_lengths<const N: usize>(')
    single='k::check(d[0])?;Ok(k::optional(&d[1..]))'
    patch('resolve_length',single,'k::lengths([value],[basis],calc)','k::resolved(reply.map(|v|[v]))')
    for n,name in enumerate(['resolve_signed_edges','resolve_nonneg_edges','resolve_margins'],21):
        args='style.margin,[basis,None],style.writing,0,style.trimmed_margins' if n==23 else '*values,[basis,None],Writing::default(),0,[false;4]'
        patch(name,'k::check(d[0])?;Ok(core::array::from_fn(|i|k::unit(d[i+1])))',f'k::geom({n},{args},LayoutUnit::ZERO,calc)','k::sides(reply)')
    patch('resolve_stretch',single,'k::geom(24,style.margin,[basis,inline_basis],style.writing,axis,style.trimmed_margins,edges,calc)','k::resolved(reply.map(|v|[v]))')
    if not observe:
        for name in ['resolve_length_slow','resolve_signed_one','resolve_nonneg_one','resolve_signed_edges_slow','resolve_nonneg_edges_slow']:
            patch(name,'unreachable!("internal to K")')
    save()
    load('positioned')
    patch('relative_offset','k::check(d[0])?;Ok(LayoutPoint{x:k::unit(d[1]),y:k::unit(d[2])})',
          'k::geom(25,inset,basis,writing,0,[false;4],U::ZERO,calc)',
          'match reply{Ok(p)=>vec![0,k::raw(p.x),k::raw(p.y)],Err(e)=>vec![k::diag(e)]}')
    patch('abspos_self_alignment','k::alignment(&d)','k::aligned(style,axis)','k::align(reply)')
    save()
    load('style_forms')
    text=text.replace('SharedTextProperties(Arc<','SharedTextProperties(pub(crate) Arc<').replace('struct StoredTextProperties {\n    values:', 'pub(crate) struct StoredTextProperties {\n    pub(crate) values:')
    patch('evaluate','k::optional(&d[1..])','k::keyword(self,sizes,available)',
          '{let mut a=vec![self.is_intrinsic() as u32];a.extend(k::opt(reply));a.extend(self.name().bytes().map(u32::from));a}')
    patch('font_size_unit','k::check(d[0])?;Ok(k::unit(d[1]))','[32,self.font.size.to_bits()]','match reply{Ok(x)=>[0,k::raw(x)],Err(e)=>[k::diag(e),0]}')
    patch('resolve_indent','k::status(&d)?;Ok(k::unit(d[2]))','k::indent(self,basis,calc)','{let [a,b]=k::refused(&reply);[a,b,reply.map(k::raw).unwrap_or_default()]}')
    patch('used_line_height','k::optional(&d)','k::style(38,self)','k::opt(reply)')
    patch('set_line_height','''k::status(&d)?;self.line_height=k::optional(&d[2..]);self.properties=(d[4]!=0).then(||k::properties(&d[5..]).into());Ok(())''','k::set(self,value,calc)','k::changed(self,&reply)')
    patch('eq','d[0]!=0','{let mut a=k::text(35,&self.0.values);a.extend(k::props(&other.0.values));a}','[reply as u32]')
    if observe:
        patch('refusal','','{let mut a=k::refusal(self,style,paragraph);a[0]=41;a.push(measured as u32);a}','[k::prop_code(reply)]')
    else:
        patch('name','k::name(&k::call(&k::key_defaults(self))[3..])')
        patch('is_intrinsic','k::call(&k::key_defaults(self))[0]!=0')
        patch('default','k::properties(&k::call(&[31])).indent')
        patch('default','k::properties(&k::call(&[31])).tab_size.unwrap()',start=text.index('impl Default for TabSize'))
        patch('from','''let v=k::call(&k::text(36,&values));Self(Arc::new(StoredTextProperties{values:k::properties(&v),check:TextProperties::refusal}))''')
        patch('deref','''let d=k::call(&k::text(36,&self.0.values));assert_eq!(d,k::props(&self.0.values));&self.0.values''')
        patch('fmt','k::properties(&k::call(&k::text(37,&self.0.values))).fmt(f)')
        patch('unsupported','k::prop(k::call(&k::refusal(&self.0.values,style,paragraph))[0])')
        patch('unsupported_measurement','k::prop(k::call(&k::refusal(&self.0.values,style,Some(writing)))[1])')
        patch('refusal','k::prop(k::call(&k::refusal(self,style,paragraph))[measured as usize])')
        patch('properties_mut','''let d=k::call(&k::style(39,self));self.properties=Some(k::properties(&d).into());&mut Arc::get_mut(&mut self.properties.as_mut().unwrap().0).unwrap().values''')
        patch('paragraph_length','unreachable!("internal to K")')
    save()
    load('calculation')
    text=(here/'program.rs').read_text()+'\n'+text
    results='''match &reply{Ok(v)=>vec![0,v.length_power() as u32,v.nodes() as u32,v.reads_basis() as u32],Err(e)=>vec![if *e=="calc"{1}else{2}]}'''
    if observe:
        patch('compare','','validation(Operation::Function(function),&arguments)',results)
        patch('binary','','validation(Operation::Binary(op),&[left.clone(),right.clone()])',results)
        for tag,name in enumerate(['insert_value','insert_length']):
            patch(name,'',f'program(&value,&[11,{tag}])',
                '''{let slice=&self.expressions[old..];let mut a=vec![error,slice.len() as u32,(!prior&&self.compare.is_some()||slice.len()>1) as u32];a.extend(slice.iter().copied().flat_map(k::expr));a}''',
                pre='let old=self.expressions.len();let prior=self.compare.is_some();',post='let error=0;' if tag==0 else 'let error=if reply.is_err(){2}else{0};')
    else:
        text=adapt_calc(text)
    save()
    for folder in ['tests','examples']:
        for f in (ws.RUST/'layout/api'/folder).rglob('*'):
            if f.is_file():assert f.read_bytes()==(work/f.relative_to(ws.RUST)).read_bytes()
    if reuse:
        # Let Cargo reuse unchanged sources while still executing every suite.
        files=['Cargo.lock',*(x.relative_to(work) for x in (work/'layout/api').rglob('*') if x.is_file())]
        for f in files:
            dest=cached/f
            if not dest.exists() or dest.read_bytes()!=(work/f).read_bytes():
                dest.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(work/f,dest)
        return cached
    return work

def capture():
    work=prepare(True)
    log=out/'calls.bin'
    log.write_bytes(b'')
    return ws.suite(work,'exact-layout','--','--include-ignored',env={'LENGTHS_TRACE':str(log)})

if __name__=='__main__': capture()

def adapt_calc(text):
    text=ws.method(text,'from',body='let mut a=vec![15,0];a.extend(k::expr(expression));Self::Linear(k::expression(&k::call(&a)))')
    return text[:text.index('/// The most nodes')]+(here/'calculation.rs').read_text()+'\n'+text[text.index('#[cfg(test)]\nmod tests'):]

def bindings():
    wasm=out/'wasm'
    wasm.mkdir(exist_ok=True)
    target='wasm32-unknown-unknown'
    def run(*cmd):subprocess.run(cmd,cwd=ws.RUST,check=True)
    run(os.environ.get('WASM_CC','clang'),'--target='+target,'-ffreestanding','-DLASER_FREESTANDING','-ffp-contract=off','-std=c11','-O3','-c',out/'lengths.c','-o',wasm/'lengths.o')
    run(os.environ.get('WASM_AR','llvm-ar'),'rcs',wasm/'liblengths.a',wasm/'lengths.o')
    def binding(folder,*args):
        lib=folder/'liblengths_k.rlib'
        run('rustc','--edition=2024','--crate-name=lengths_k','--crate-type=rlib','-Copt-level=3',*args,out/'lengths.rs',f'-Lnative={folder}','-lstatic=lengths','-o',lib)
        return f'-Ldependency={folder} --extern=lengths_k={lib}'
    flags=binding(out)
    toolchain=subprocess.check_output(['rustc','-vV'],cwd=ws.RUST,text=True)
    host=next(line.split()[1] for line in toolchain.splitlines() if line.startswith('host:'))
    host_key='CARGO_TARGET_'+host.upper().replace('-','_')+'_RUSTFLAGS'
    return {host_key:flags,'RUSTDOCFLAGS':flags,
            'CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS':binding(wasm,'--target',target)}

def integrated():
    # Cargo cannot see a change behind a --extern path. Rewrite the adapter
    # unless both newly linked Rust archives (including K) match the last
    # successful run byte for byte. Invalidate reuse across interruptions.
    previous=out/'evidence.json'
    libs=[out/'liblengths_k.rlib',out/'wasm/liblengths_k.rlib']
    old=[]
    if previous.is_file():
        if json.loads(previous.read_text()).get('passed') and all(p.is_file() for p in libs):
            old=[p.read_bytes() for p in libs]
        previous.unlink()
    env=bindings()
    work=prepare(False, same_libraries=old==[p.read_bytes() for p in libs])
    return [ws.suite(work,p,'--','--include-ignored',env=env) for p in ['exact-layout','exact-layout-flex']]
