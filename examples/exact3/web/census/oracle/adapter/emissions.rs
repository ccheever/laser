// K supplies the order and boundaries. Cache capture, iteration and
// serialization consume the same list without rebuilding a sorted map.
type CensusMirror = Vec<(String,Vec<&'static str>)>;

#[derive(Default)]
pub(crate) struct CensusLog<const DEST: u8> {
    wire: Vec<u8>,
    labels: Vec<(std::ops::Range<usize>, &'static str)>,
}

impl<const DEST:u8> CensusLog<DEST> {
    pub(crate) fn entry(&mut self,key:String) -> CensusTarget<'_,DEST> {
        CensusTarget(self,key)
    }

    fn append(&mut self,key:&str,class:&'static str) {
        let n = u32::try_from(key.len()).unwrap();
        let m = u32::try_from(class.len()).unwrap();
        let store = [key.as_bytes(),class.as_bytes()].concat();
        let start = self.wire.len();
        let end = start+9+store.len();
        self.wire.resize(end,0);
        let row = k::WebCensusEmission { key:0, class_name:1, document:1, destinations:DEST };
        let length = k::web_census_delta(row,1,&[0,n,n,m],&store,&mut self.wire[start..]).unwrap();
        assert_eq!(usize::try_from(length).unwrap(),end-start);
        self.labels.push((start+9..start+9+key.len(),class));
    }

    pub(crate) fn clear(&mut self) {
        // This log has only one destination. Retain no prior document
        // references once a reset supersedes every earlier record.
        self.wire.clear();
        self.labels.clear();
        census_event(&mut self.wire,4,"","");
        self.labels.push((0..0,""));
    }

    fn events(&self) -> Vec<u8> {
        let mut bytes = vec![0;self.wire.len()];
        let n = k::web_census_events(&self.wire,DEST.into(),&mut bytes).unwrap();
        bytes.truncate(usize::try_from(n).unwrap());
        bytes
    }

    pub(crate) fn clone(&self) -> CensusMirror {
        let mut indices = vec![0;self.labels.len()];
        let n = k::web_census_entries(&self.wire,DEST.into(),&mut indices).unwrap();
        let order=&indices[..usize::try_from(n).unwrap()];
        let mut spans=Vec::with_capacity(order.len()*2);
        for &i in order {
            let (span,_)=&self.labels[i as usize];
            spans.extend([u32::try_from(span.start).unwrap(),u32::try_from(span.len()).unwrap()]);
        }
        let mut heads=vec![0;order.len()];
        let groups=k::web_census_heads(&self.wire,&spans,&mut heads).unwrap();
        let mut map=CensusMirror::with_capacity(usize::try_from(groups).unwrap());
        let mut previous=None;
        for (&i,head) in order.iter().zip(heads) {
            let (span,class)=&self.labels[i as usize];
            let key=std::str::from_utf8(&self.wire[span.clone()]).unwrap();
            if let Some(pair)=previous { assert!(pair<(key,*class),"unordered K snapshot"); }
            previous=Some((key,*class));
            if head==1 { map.push((key.to_owned(),Vec::new())); }
            let (name,classes)=map.last_mut().unwrap();
            assert_eq!(name.as_str(),key);
            classes.push(*class);
        }
        assert_eq!(map.len(),groups as usize);
        map
    }

    #[cfg(test)]
    pub(crate) fn values(&self) -> impl Iterator<Item=Vec<&'static str>> {
        self.clone().into_iter().map(|(_,classes)|classes)
    }
}

impl<const DEST:u8> IntoIterator for CensusLog<DEST> {
    type Item = (String,Vec<&'static str>);
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter { self.clone().into_iter() }
}

impl<const DEST:u8> serde::Serialize for CensusLog<DEST> {
    fn serialize<S:serde::Serializer>(&self,serializer:S) -> Result<S::Ok,S::Error> {
        serializer.collect_map(self.clone())
    }
}

pub(crate) struct CensusTarget<'a,const DEST:u8>(&'a mut CensusLog<DEST>,String);
impl<const DEST:u8> CensusTarget<'_,DEST> {
    pub(crate) fn or_default(self) -> Self { self }
    pub(crate) fn extend(self,classes:impl IntoIterator<Item=&'static str>) {
        for class in classes { self.0.append(&self.1,class); }
    }
}
