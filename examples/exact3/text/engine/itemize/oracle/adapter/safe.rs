        let flags:Vec<u8>=utb.unwrap_or_default().iter().zip(utc.unwrap_or_default()).take(cluster_count).map(|(&a,&b)|a as u8|((b as u8)<<1)).collect();
        let mut words=vec![0u64;flags.len().div_ceil(64)];
        match engine_k::te_pack_safe(&flags,flags.len().try_into().unwrap(),cluster_count.try_into().unwrap(),&mut words).unwrap(){
            0=>Self::AllUnsafe,1=>Self::AllSafe,2=>Self::Inline(words[0]),3=>Self::Heap(words.into_boxed_slice()),_=>panic!("safe capacity")
        }
    }
    pub fn is_safe(&self,idx:usize)->bool{
        let words=match self {
            Self::AllSafe=>return true,Self::AllUnsafe=>return false,Self::Inline(w)=>core::slice::from_ref(w),Self::Heap(w)=>w.as_ref()
        };
        u32::try_from(idx).is_ok_and(|i|engine_k::te_bit_safe(words,i).unwrap())
    }
}
