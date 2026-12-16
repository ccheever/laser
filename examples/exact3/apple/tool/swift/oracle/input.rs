impl SwiftHooks {
    fn swift_bits(&self) -> [u8;121] {
        [/* fields */]
    }

    fn split_cells(&self) -> Vec<u32> {
        self.route_splits.iter().flat_map(|&(id,w,min,max)|[id,w,min,max]).collect()
    }

    fn route_bytes(&self)->Vec<u8>{
        let mut b=Vec::new();
        for (id,words) in &self.route_detents {
            b.extend(id.to_le_bytes());
            b.extend(u32::try_from(words.len()).unwrap().to_le_bytes());
            for text in words {
                b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
                b.extend(text.as_bytes());
            }
        }
        b
    }

    fn contacts(&self) -> Vec<u8> {
        let mut bytes=Vec::new();
        for name in &self.contact_surfaces {
            bytes.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
            bytes.extend(name.as_bytes());
        }
        bytes
    }
}
