        let mut row=[interval[0],interval[1],piece.left,piece.right,piece.fragment.unwrap_or_default()[0],0.];
        let packed=engine_k::te_fragment(&mut row,cell==piece.first,cell==piece.last,before,after,visual.try_into().unwrap(),piece.next_visual.try_into().unwrap()).unwrap();
        assert_ne!(packed,u64::MAX);
        if let Some(previous)=piece.fragment.replace([row[4],row[5]]){
            if packed&1==0 {piece.fragments.push(previous);}
        }
        piece.next_visual=(packed>>1)as usize;
    }
