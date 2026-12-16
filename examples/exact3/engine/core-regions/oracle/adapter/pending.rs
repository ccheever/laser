
// These buffers hold the K index and host values until Instances
// takes ownership in its required native representation.
#[derive(Default)]
pub(crate) struct PendingSlots {
    ids: Vec<u32>,
    values: Vec<Value>,
}

impl PendingSlots {
    fn insert(&mut self, id:u32, value:Value) {
        let n=u32::try_from(self.ids.len()).unwrap();
        self.ids.push(0);
        assert!(regions_k::ffi::cr_stage(&mut self.ids,n,id).unwrap());
        self.values.push(value);
    }

    fn get(&self,id:&u32)->Option<&Value> {
        let token=regions_k::ffi::cr_locate(&self.ids,*id).unwrap();
        token.checked_sub(1).map(|i| &self.values[i as usize])
    }

    fn publish(self)->BTreeMap<u32,Value> {
        self.ids.into_iter().zip(self.values).collect()
    }
}
