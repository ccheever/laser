include!(concat!(env!("EA_BUILD"),"/stock_inventory.rs"));

fn vector(case:usize,t:&Inventory) {
    let expected=summary(t);
    let numbers:Vec<u64>=expected.split(|c:char|!c.is_ascii_digit())
        .filter(|s|!s.is_empty()).map(|n|n.parse().unwrap()).collect();
    assert_eq!(numbers.len(),12);
    assert_eq!(numbers[2],t.row.len() as u64);
    println!("pub fn test_ea_inventory_{case}() -> bool:\n\tfacets no_gc, fuel");
    println!("\tvar rows: FixedArray[EaInventoryRow,{}]=fixed_new()",t.row.len());
    println!("\tvar families: FixedArray[EaFamily,{}]=fixed_new()",t.family.len());
    for (i,(f,sites)) in t.family.iter().enumerate(){
        assert_eq!(f.len(),1);
        println!("\tfamilies[{i}]=EaFamily(name: {}, sites: {sites})",f.as_bytes()[0]);
    }
    for (i,r) in t.row.iter().enumerate(){
        assert_eq!(r.family.len(),1);
        let c=r.compares;
        println!("\trows[{i}]=inventory_row(family: {}, id: b{:?}, status: b{:?}, session: {}, generation: {}, owner: {}, findings: {})",
            r.family.as_bytes()[0],r.id,r.status,c.session as u8,c.generation as u8,c.owner as u8,r.finding.len());
    }
    println!("\tlet t=inventory_summary(rows: rows.as_slice(), families: families.as_slice())");
    for (i,name) in ["findings","native","","carried","interface_count","refused","absent","session","generation","owner","sites"].iter().enumerate(){
        if !name.is_empty(){println!("\tif t.{name}!={}: return false",numbers[i]);}
    }
    println!("\treturn true\n");
}

fn main(){
    let mut t:Inventory=serde_json::from_reader(std::io::stdin()).unwrap();
    if std::env::args().nth(1).is_some(){return receiver_tests(t)}
    println!("from \"types.lsrk\" import EaInventoryRow, EaFamily, EaSummary\nfrom \"inventory.lsrk\" import inventory_row, inventory_summary\n");
    vector(0,&t);
    // Empty family, multiple protocols, rejected prefix and missing comparisons.
    t.row.truncate(2);
    t.family=BTreeMap::from([("X".into(),5),("Q".into(),12)]);
    for r in &mut t.row {
        r.family="Q".into();
        r.status="carried".into();
        r.compares=Compares{session:true,generation:true,owner:true};
        r.finding=vec!["finding".into()];
    }
    t.row[0].id="e-native-".into();
    t.row[1].id="ae-native-".into();
    vector(1,&t);
    t.row[0].id="e-native-child".into();
    for (i,s) in ["refused","carried-extra","carried","carried","carried","interface","absent","unknown","absent-extra","interface-extra","refused-extra"].iter().enumerate(){
        t.row[1].status=(*s).into();
        t.row[1].compares=Compares{session:i!=2,generation:i!=3,owner:i!=4};
        vector(i+2,&t);
    }
}

fn receiver_tests(mut t:Inventory){
    println!("from \"types.lsrk\" import EaProtocolRow\nfrom \"receivers.lsrk\" import receiver_errors\n");
    fn names(data:&mut String,values:impl IntoIterator<Item=impl AsRef<str>>)->usize{
        let start=data.len();
        for value in values {data.push_str(value.as_ref());data.push('\0');}
        start
    }
    fn table(index:usize,t:&Inventory,inputs:&[(String,BTreeSet<String>)]){
        let mut data=String::new();
        println!("pub fn test_ea_protocol_{index}() -> bool:\n\tfacets no_gc, fuel\n\tvar rows: FixedArray[EaProtocolRow,{}]=fixed_new()",t.row.len());
        for (i,r) in t.row.iter().enumerate(){
            let c=names(&mut data,&r.configuration);
            let p=names(&mut data,&r.protocol);
            let v=names(&mut data,&r.via);
            println!("\trows[{i}]=EaProtocolRow(config: {c}, protocol: {p}, via: {v}, end: {})",data.len());
        }
        println!("\tlet data=b\"{}\"",data.replace('\0',"\\x00"));
        for (cfg,found) in inputs{
            let errors=compare(t,cfg,found);
            let mut set=String::new();
            names(&mut set,found);
            println!("\tif receiver_errors(rows: rows.as_slice(), data:, config: b\"{cfg}\", found: b\"{}\")!={}: return false",set.replace('\0',"\\x00"),errors.len());
        }
        println!("\treturn true\n");
    }
    let all:Vec<_>=t.configuration.keys().map(|c|(c.clone(),t.row.iter()
        .filter(|r|r.configuration.contains(c)).flat_map(|r|r.protocol.iter().cloned()).collect())).collect();
    table(0,&t,&all);
    // Include disabled rows, duplicate declarations, an extra receiver,
    // unresolved forwarding and equal-length names which differ at the end.
    t.row.truncate(3);
    for (i,r) in t.row.iter_mut().enumerate(){
        r.configuration=vec![if i==2{"other"}else{"here"}.into()];
        r.protocol=vec!["ab".into()];
        r.via=vec!["ac".into()];
    }
    let cases:Vec<_>=["here","other","here2"].into_iter().flat_map(|c|
        (0..16).map(move|mask|(c.to_string(),["a","ab","ac","abc"].into_iter().enumerate()
            .filter(|(i,_)|mask&(1<<i)!=0).map(|(_,s)|s.to_string()).collect()))).collect();
    table(1,&t,&cases);
}
