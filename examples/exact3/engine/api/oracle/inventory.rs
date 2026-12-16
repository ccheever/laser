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
