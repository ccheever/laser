#[derive(Clone,Default)]
pub(super) struct Names(Vec<u32>);
impl FromIterator<[PartFeature;7]> for Names{
    fn from_iter<T:IntoIterator<Item=[PartFeature;7]>>(iter:T)->Self{
        let features:Vec<u32>=iter.into_iter().flatten().flat_map(|f|[f.ordinal,f.exposed as u32]).collect();
        let mut words=vec![0;features.len()/2];
        assert_eq!(group_bridge::p3_source_names(&features,&mut words).unwrap(),0);
        Self(words)
    }
}
