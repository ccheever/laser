#[derive(Default)]
struct KHeap(Vec<u64>);

impl KHeap {
    fn len(&self) -> usize { self.0.len()/2 }
    fn capacity(&self) -> usize { self.0.capacity()/2 }
    fn clear(&mut self) { self.0.clear() }
    fn reserve(&mut self, n: usize) { self.0.reserve(n*2) }
    fn push(&mut self, (depth, key): (usize, NodeKey)) {
        let n = self.len();
        self.0.resize(2*n+2, 0);
        assert!(txn_k::la_txn_queue(&mut self.0,n.try_into().unwrap(),
            depth.try_into().unwrap(),key.index,key.generation).unwrap());
    }
    fn pop(&mut self) -> Option<(usize, NodeKey)> {
        let n = self.len().try_into().unwrap();
        if !txn_k::la_txn_pop(&mut self.0,n).unwrap() {return None;}
        let key = self.0.pop().unwrap();
        Some((self.0.pop().unwrap() as usize,
            NodeKey {index:(key>>32) as u32, generation:key as u32}))
    }
}
