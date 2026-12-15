use contract_certify::{certify_property, CertVerdict};
fn main() {
    let f=contract_syntax::parse(include_str!("fixture.txt")).unwrap();
    let e=contract_syntax::inline::expand(&f).unwrap();
    let c=&f.components[0];
    let p=&c.properties[0];
    let CertVerdict::Checked{certificates,..}=certify_property(&f,&e,c,p,&Default::default()) else { panic!() };
    println!("{}\t{}",format!("{p:?}"), certificates[0].claim_digest);
}
