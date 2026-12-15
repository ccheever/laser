mod api;
mod original;
mod wc {pub(crate) use crate::api;}
mod candidate {
    use contract_syntax::Span;
    use crate::original::TextStyle;
    include!("styles.inc");
}
use contract_syntax::Span;
use original::TextStyle;
fn main(){
    let mut reference=original::TextStyles::new();
    let mut actual=candidate::TextStyles::new();
    let mut seed=813u32;
    let mut fresh=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed>>16};
    let tags=["box","title","é","😀","","title2"];
    let (mut inserts,mut lookups,mut scans)=(0,0,0);
    for _ in 0..5000{
        let k=(Span::at(fresh()%5,fresh()%4,fresh()%2,fresh()%2),fresh()%2,tags[fresh() as usize%6].to_owned());
        let yes=fresh()%5;
        let value=(yes!=0).then_some(TextStyle{native:Some(yes>=3),font:None,layout:vec![],parent_horizontal_flex:Some(yes%2==1)});
        let modify=|v:&mut Option<TextStyle>|if *v!=value{*v=None;};
        assert!(reference.get(&k)==actual.get(&k));
        lookups+=1;
        reference.entry(k.clone()).and_modify(modify).or_insert(value.clone());
        actual.entry(k.clone()).and_modify(modify).or_insert(value);
        inserts+=1;
        assert!(reference.get(&k)==actual.get(&k));
        lookups+=1;
        assert!(reference.range(k.clone()..).eq(actual.range(k..)));
        scans+=1;
    }
    println!("{inserts} inserts, {lookups} lookups and {scans} range scans matched over {} distinct keys",reference.len());
}
