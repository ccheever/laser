paths=['src/app_modules.rs','src/ibex_carrier.rs','src/mac_calls.rs','src/mac_calls/modules.rs']
def base(tree):
    a,b,c,d=[(tree/p).read_text() for p in paths]
    guard=b.split('let result = if ')[1].split(' {')[0]
    local=a.split('.filter(|m| ')[1].split(')\n')[0].replace('plan.str(m.package)','package')
    store=c.split('env!("EXACT_MAC_STORE_SOURCES")',1)[1].split('\n')[0]
    assert 'request.sequence.checked_add(1)' in a and 'if request.complete.is_some()' in a
    assert 'job.complete(done.id, result).is_ok()' in d
    return '''
fn local(package:&str)->bool {'''+local+'''}
fn store(sources:&str,name:&str)->bool {sources'''+store+'''}
fn open(plan:*const u8,plan_len:usize,ibc:*const u8,ibc_len:usize)->bool { !('''+guard+''') }
struct Worker{waiting:usize}
fn idle(worker:Option<Worker>)->bool {worker'''+c.split('raw.cast::<Worker>()\n        .as_ref()')[-1].split('\n}')[0]+'''}
fn pump(turn:u32,calls:&[u8])->bool {('''+b.split('for _ in ')[1].split(' {')[0]+''').contains(&turn) && !calls.is_empty()}
fn resume(done:Option<Option<bool>>)->u32 {
    let Some(result)=done else{return 0};
    if result.is_some_and(|x|x){2}else{1}
}
'''
def oracle(tree):
    return base(tree)+r'''
fn main(){
    let null=std::ptr::null();let p=&1u8 as *const u8;
    for a in [null,p]{for b in [null,p]{for n in [0,1,usize::MAX]{for m in [0,1,usize::MAX]{
        case!(apple_calls_open,open(a,n,b,m),!a.is_null(),n,!b.is_null(),m);
    }}}}
    for bit in [true,false]{
        for count in [0,1,2,usize::MAX-1,usize::MAX]{
            case!(apple_calls_idle,idle(bit.then_some(Worker{waiting:count})),bit,count);
            let prior=count as u64;
            case!(apple_calls_sequence,if bit{0}else{prior.checked_add(1).unwrap_or(0)},bit,prior);
        }
        for has in [true,false]{for ok in [true,false]{
            case!(apple_calls_resume,resume(bit.then_some(has.then_some(ok))),bit,has,ok);
        }}
    }
    for turn in [0,1,63,64,65,u32::MAX]{for n in [0,1,4]{
        case!(apple_calls_pump,pump(turn,&[0;4][..n]),turn,n);
    }}
    for s in ["","local","local/","local/x","local//","localé","Local/"," local/","local/\0"]{
        case!(apple_calls_local,local(s),s.as_bytes());
    }
    for s in ["","\n","a\nb","a\r\nb\n","a\r","é\n\n","discardDraft\ncountChars","a\0b"]{
        for n in ["","a","b","a\r","é","discardDraft","countChars","a\0b"]{
            case!(apple_calls_store,store(s,n),s.as_bytes(),n.as_bytes());
        }
    }
}
'''
def generate(tree):
    return base(tree)+r'''
fn main(){
    let mut seed=8045023u64;
    let mut compared=0usize;
    for i in 0..1000000 {
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};
        let mut s=if i%3==0 {"local/".to_string()}else{String::new()};
        for _ in 0..next()%81 {s.push(['\r','\n','\0','é','a','/','↙','x'][next()%8]);}
        let n=if i%4==0 {s.as_str()}else{s.lines().nth(next()%8).unwrap_or("")};
        assert_eq!(local(&s),k::apple_calls_local(s.as_bytes()).unwrap(),"{s:?}");
        assert_eq!(store(&s,n),k::apple_calls_store(s.as_bytes(),n.as_bytes()).unwrap(),"{s:?} {n:?}");
        compared+=1;
    }
    println!("{{\"local\":{compared},\"store\":{compared}}}");
}
'''
faults=[
 ('prior+1','prior+2','apple_calls_sequence'),
 ('package.len>=6','package.len>6','apple_calls_local'),
 ('size!=0','size==0','apple_calls_open'),
 ('turn<64','turn<=64','apple_calls_pump'),
 ('end-1]==13','end-1]==14','apple_calls_store'),
 ('waiting==0','waiting!=0','apple_calls_idle'),
 ('result and completed','result or completed','apple_calls_resume')]

def install(tree):
    src,ibex,worker,jobs=[tree/p for p in paths]
    def patch(path,changes):
        s=path.read_text()
        for old,new in changes:
            assert s.count(old)==1,old
            s=s.replace(old,new)
        path.write_text(s)
    patch(src,[
        ('plan.str(m.package).starts_with("local/")','crate::k_calls::apple_calls_local(plan.str(m.package).as_bytes()).unwrap()'),
        ('nested.request.package.starts_with("local/")','crate::k_calls::apple_calls_local(nested.request.package.as_bytes()).unwrap()'),
        ('if request.complete.is_some() {','''let sequence=crate::k_calls::apple_calls_sequence(request.complete.is_some(),request.sequence).unwrap();
        if sequence==0 {'''),
        ('        let Some(sequence) = request.sequence.checked_add(1) else {\n            return Verdict::Dropped;\n        };\n','')])
    patch(ibex,[
        ('plan.is_null() || plan_len == 0 || ibc.is_null() || ibc_len == 0',
        '!crate::k_calls::apple_calls_open(!plan.is_null(),plan_len as u64,!ibc.is_null(),ibc_len as u64).unwrap()'),
        ('for _ in 0..64 {','for turn in 0..u32::MAX {\n        if !crate::k_calls::apple_calls_pump(turn,1).unwrap() {break;}'),
        ('if calls.is_empty() {','if !crate::k_calls::apple_calls_pump(turn,calls.len() as u64).unwrap() {')])
    patch(worker,[
        ('raw.cast::<Worker>()\n        .as_ref()\n        .is_some_and(|worker| worker.waiting == 0)',
        '''{let worker=raw.cast::<Worker>().as_ref();
        crate::k_calls::apple_calls_idle(worker.is_some(),worker.map_or(0,|w|w.waiting as u64)).unwrap()}'''),
        ('env!("EXACT_MAC_STORE_SOURCES").lines().any(|n| n == name)',
        'crate::k_calls::apple_calls_store(env!("EXACT_MAC_STORE_SOURCES").as_bytes(),name.as_bytes()).unwrap()'),
        ('worker.waiting == 0\n        && env!("EXACT_MAC_STORE_SOURCES")\n            .lines()\n            .any(|name| name == "discardDraft")',
        'crate::k_calls::apple_calls_idle(true,worker.waiting as u64).unwrap() && crate::k_calls::apple_calls_store(env!("EXACT_MAC_STORE_SOURCES").as_bytes(),b"discardDraft").unwrap()')])
    patch(jobs,[
        ('env!("EXACT_MAC_STORE_SOURCES")\n                .lines()\n                .any(|n| n == call.source)',
         'crate::k_calls::apple_calls_store(env!("EXACT_MAC_STORE_SOURCES").as_bytes(),call.source.as_bytes()).unwrap()'),
        ('''if done
            .result
            .is_some_and(|result| job.complete(done.id, result).is_ok())''',
        '''let has=done.result.is_some();
        let completed=done.result.is_some_and(|result|job.complete(done.id,result).is_ok());
        if crate::k_calls::apple_calls_resume(true,has,completed).unwrap()==2''')])
