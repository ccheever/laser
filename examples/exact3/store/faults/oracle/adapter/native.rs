    pub fn images(&self,root:&Path,mut visit:impl FnMut(BTreeMap<String, Vec<u8>>)) {
        let mut output=vec![0;8192];
        let mut counts=self.0.get();
        loop{
            let size=kcuts::sf_cut(root.as_os_str().as_encoded_bytes(),&self.1,&mut counts,&mut output).unwrap();
            assert_ne!(size,u32::MAX);
            if size as usize<=output.len(){output.truncate(size as usize);break}
            output.resize(size as usize,0);
        }
        let mut b=output.as_slice();
        while !b.is_empty(){
            let map=(0..num(&mut b)).map(|_|(String::from_utf8(field(&mut b).to_vec()).unwrap(),field(&mut b).to_vec())).collect();
            visit(map);
        }
        self.0.set(counts);
    }
    pub fn sampled(&self)->usize{self.0.get()[0] as usize}
    pub fn masked(&self)->usize{self.0.get()[1] as usize}
}

pub fn masks(sectors:usize)->Vec<u32>{
    let mut v=[0;104];
    let n=kcuts::sf_masks(sectors.try_into().unwrap(),&mut v).unwrap();
    assert_ne!(n, u32::MAX, "invalid sector count");
    v[..n as usize].to_vec()
}
