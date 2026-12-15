patch('touching.rs',{'fn of(a: Entity':'''        let pack = |e: Entity| ((e.index as u64) << 32) | e.generation as u64;
        if laser_k::kin_pair_of(pack(a),pack(b)).unwrap()==pack(a) {
            Pair {low:a,high:b}
        } else {
            Pair {low:b,high:a}
        }'''})
