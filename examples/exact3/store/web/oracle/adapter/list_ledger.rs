#[derive(Default,Clone)]
pub(super) struct Ledger {
    state:[u32;3],
    addresses:Vec<[u64;4]>,
    bytes:Vec<u64>,
}

impl Ledger {
    fn record(&mut self, tree:&Tree) {
        use crate::k;
        assert!(k::sw_list_reset(&mut self.state,self.addresses.as_flattened_mut(),&mut self.bytes).unwrap());
        for at in tree.pages() {
            let size=k::sw_job_storage(self.state[1],self.addresses.len().try_into().unwrap()).unwrap();
            assert_ne!(size,u32::MAX);
            if size as usize!=self.addresses.len() {
                self.addresses.resize(size as usize,[0;4]);
                self.bytes.resize(size as usize,0);
                assert!(k::sw_job_grow(&self.state,self.addresses.as_flattened_mut()).unwrap());
            }
            assert!(k::sw_list_account(&mut self.state,self.addresses.as_flattened_mut(),&mut self.bytes,at.file).unwrap());
        }
    }
    fn live(&self,f:&RunFile)->u64 {
        crate::k::sw_list_charge(&self.state,self.addresses.as_flattened(),&self.bytes,f.number,f.referenced).unwrap()
    }
}

fn identity(item:&Item)->[u64;5] {
    match *item {
        Item::File(f)=>[f.number as u64,f.id,f.end,f.referenced,f.values as u64],
        Item::Child{first,at}=>[first as u64,at.file as u64,at.offset,at.checksum as u64,2],
    }
}
