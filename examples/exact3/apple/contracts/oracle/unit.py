paths=['applier_scope.rs']
def table(tree):
    return (tree/paths[0]).read_text()+'''
fn index(s:&str)->u32 {NON_APPLIER.iter().position(|x|*x==s).map_or(0,|i|i as u32+1)}
'''
def oracle(tree):
    import json,re
    names=sorted(p.name for p in (tree/'swift').glob('*.swift'))
    source=(tree/'tests/source_contract.rs').read_text()
    names+=re.findall(r'"(\w+\.swift)"',source.split('fn startup_and_input_count')[1].split('\n}')[0])
    return table(tree)+'''
fn main(){
    let mut inputs=std::collections::BTreeSet::from(['''+','.join(map(json.dumps,names))+r''',"","App","App.swift\0","app.swift","é.swift"]);
    inputs.extend(NON_APPLIER);
    for name in inputs{
        assert_eq!(index(name)>0,NON_APPLIER.contains(&name));
        case!(apple_contracts_index,index(name),name.as_bytes());
        if index(name)>0 {
            let extra=name.to_owned()+"!";
            case!(apple_contracts_index,index(&extra),extra.as_bytes());
        }
    }
}
'''
def generate(tree):
    return table(tree)+r'''
fn main(){
    let mut seed=1928023u64;
    let mut compared=0usize;
    for i in 0..1000000{
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};
        let mut name=String::from(NON_APPLIER[next()%NON_APPLIER.len()]);
        let j=next()%name.len();
        match i%7 {
            0=>name.truncate(j),1=>name.push('\0'),2=>{name.remove(j);},
            3=>name.insert(j,'é'),4=>name.make_ascii_lowercase(),
            5=>{name.clear();for _ in 0..next()%100{name.push((32+next()%95)as u8 as char);}},_=>{}
        }
        assert_eq!(index(&name),k::apple_contracts_index(name.as_bytes()).unwrap(),"{name:?}");
        compared+=1;
    }
    println!("{{\"index\":{compared}}}");
}
'''
faults=[('b"App.swift"','b"app.swift"','apple_contracts_index'),
        ('return 23','return 22','apple_contracts_index'),
        ('return 0','return 1','apple_contracts_index')]
def install(tree):
    # The test includes the table from its parent directory. Expose only
    # the generated safe wrapper through the linked session crate.
    with (tree/'src/lib.rs').open('a') as f:
        f.write('\npub use k_contracts::apple_contracts_index;\n')
    (tree/paths[0]).write_text('''struct NonApplier;
const NON_APPLIER: NonApplier=NonApplier;
impl NonApplier {
    fn contains(&self,name:&&str)->bool {
        exact_apple_session::apple_contracts_index(name.as_bytes()).unwrap()!=0
    }
}
''')
