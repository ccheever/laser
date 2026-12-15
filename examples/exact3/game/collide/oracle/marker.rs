fn marker_and_wire()->String {
    use crate::near::{Facet,Triangles};
    use exact_game_core::Entity;
    let a=Facet(&Triangles);
    let b=Facet(&Triangles);
    let lo=Entity{index:17,generation:1};
    let hi=Entity{index:20,generation:2};
    let list=Contacts::new(vec![Contact::new(lo,hi,Phase::Began),Contact::new(hi,lo,Phase::Ended)]);
    format!("{} {a:?} {:?}",a==b,exact_game_data::encode(&list))
}
