"""Materialize the const-generic arguments required by the Rust engine.

Keep the original expressions in a separate executable as an oracle.
Only the K results enter the adapted example source. Each runtime open
also checks the selected instantiation against the concrete Links value.
"""
def configure(examples):
    pieces=['''include!(env!("BINDINGS"));
fn word(index:u32,field:u32)->String {
    let mut b=[0u8;128];
    let n=ffi::cp_input(index,field,&mut b).unwrap();
    std::str::from_utf8(&b[..n as usize]).unwrap().to_owned()
}
fn capture<const D:bool,const E:bool,const R:bool,const S:u32>() -> (bool,bool,bool,u32) {
    (D,E,R,S)
}
fn main(){''']
    for index,name in enumerate(examples):
        if not name:continue
        source=(src/'examples'/(name+'.rs')).read_text()
        spec=source.split('fn main() {',1)[1].split('product::open::<',1)
        if len(spec)==2:
            constants,args=spec
            expected='capture::<'+args.split('>(',1)[0]+'>()'
        else:
            assert name=='bare_hello'
            constants='const LINKS:'+spec[0].split('const LINKS:',1)[1].split('let plan',1)[0]
            expected='(LINKS.data.is_some(),false,false,LINKS.selection())'
        base_name='BASE' if 'const BASE:' in constants else 'LINKS'
        pieces.append('''{
            %s
            let original=%s;
            let links=%s;
            let i=%d;
            let chosen=ffi::cp_product(i,links.selection(),links.data.is_some(),
                links.regions.is_some(),links.routes.is_some()).unwrap();
            let bits=chosen>>32;
            let flags=(bits&1!=0,bits&2!=0,bits&4!=0,chosen as u32);
            if i==13 {
                assert_eq!((flags.0,flags.3),(original.0,original.3));
            } else { assert_eq!(flags,original,"example {}",i); }
            let stem=word(i,0);
            println!("{} {}{} {}{} {} {} {} {}",i,stem,word(i,1),stem,word(i,2),
                     flags.0,flags.1,flags.2,flags.3);
        }'''%(constants,expected,base_name,index))
    pieces.append('}')
    (work/'select.rs').write_text('\n'.join(pieces))
    compile_rs(work/'select.rs',libs,[k for k in libs if k.startswith('exact_')],
               'select',3,['-Copt-level=0'])
    answers={}
    for line in run(3,work/'select').splitlines():
        i,link,plan,data,edits,routes,mask=line.split()
        answers[int(i)]=(link,plan,data,edits,routes,mask)
    assert sorted(answers)==[i for i,n in enumerate(examples) if n]
    ev['products']=answers
    return answers

def specialize(body,index,choices):
    link,plan,data,edits,routes,mask=choices[index]
    for name,suffix in ((link,'rs'),(plan,'plan')):
        literal,=re.findall(r'"/([^"]+\.'+suffix+r')"',body)
        assert literal==name,(literal,name)
        body=body.replace('"/'+literal+'"','"/'+name+'"')
    if index==13:
        return body.replace('::<{ LINKS.data.is_some() }, { LINKS.selection() }>',
                            f'::<{data},{mask}>')
    start=body.index('product::open::<')
    stop=body.index('>(',start)
    return body[:start]+f'product::open::<{data},{edits},{routes},{mask}'+body[stop:]
