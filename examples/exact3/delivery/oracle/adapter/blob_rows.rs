// Both bindings are generated from the same public K record.
macro_rules! convert_blob {
    ($row:ty) => {
        impl From<Blob> for $row {
            fn from(b:Blob)->Self{
                let word=|i:usize|u64::from_le_bytes(b.sha256[i..i+8].try_into().unwrap());
                Self{d0:word(0),d1:word(8),d2:word(16),d3:word(24),bytes:b.bytes}
            }
        }
        impl From<$row> for Blob {
            fn from(r:$row)->Self{
                let mut sha256=[0;32];
                for (dst,word) in sha256.chunks_exact_mut(8).zip([r.d0,r.d1,r.d2,r.d3]){
                    dst.copy_from_slice(&word.to_le_bytes());
                }
                Self{sha256,bytes:r.bytes}
            }
        }
    };
}
convert_blob!(delivery_k::store::DelBlob);
convert_blob!(delivery_k::handoff::DelBlob);

fn same_release(a:ReleaseId,b:ReleaseId)->bool {
    delivery_k::store::del_release_equal(a.sequence,b.sequence,&a.manifest_sha256,&b.manifest_sha256).unwrap()
}
