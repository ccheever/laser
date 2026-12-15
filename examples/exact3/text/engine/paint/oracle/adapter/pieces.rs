        let mut row=[interval[0],interval[1],piece.left,piece.right,piece.edges[0].decoration.to_f64(),piece.edges[0].margin.to_f64(),piece.edges[1].decoration.to_f64(),piece.edges[1].margin.to_f64()];
        assert!(engine_k::te_piece_place(&mut row,piece.first==cell,piece.last==cell).unwrap());
        if piece.first==cell{piece.baseline=baseline.unwrap_or_default();}
        *interval=[row[0],row[1]];
        piece.left=row[2];
        piece.right=row[3];
    }
