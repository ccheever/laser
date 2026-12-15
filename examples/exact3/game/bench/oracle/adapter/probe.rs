use crate::{hier,joins};
#[test]
fn timer_and_packed_rows() {
    let mut n=0;
    assert!(crate::least(2,||n+=1).is_finite());
    assert_eq!(n,2);
    assert_eq!(crate::least(0,||panic!()),f64::INFINITY);
    assert_eq!(crate::SIZES,[25000,200000]);
    let shape=joins::Shape{entities:10,one_in:1};
    let (a,b,c)=shape.rows(2);
    assert!(shape.matches(2));
    let mut dst=[c];
    joins::write_packed(&[a],&[b],&mut dst);
    assert_eq!(joins::read_packed(&[a],&[b],&dst),6.);
}
#[test]
fn forest_cost() {
    let grove=hier::Grove{entities:100,trees:true,leaves:false};
    assert_eq!(grove.law(),10);
    assert_eq!(hier::measure(grove).rows,10);
}
#[test]
fn journal_and_scramble() {
    use crate::copies::{Cell,Cadence,Moving,Journaled};
    assert_eq!(crate::scramble(0),0xd0bd7ff3);
    let cell=Cell{moving:Moving{entities:64,percent:100,clustered:true},rows:64,cadence:Cadence::None};
    // The first sixteen writes promote the page and the journal saves all 64 rows.
    assert_eq!(Journaled::new(cell).tick(),(16+64)*48);
}
