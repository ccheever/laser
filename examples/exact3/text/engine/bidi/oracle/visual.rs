for text in ["\u{202b}א \u{ad}","","abc","אa א","ab\u{ad}\u{ad}א","\u{ad}\u{ad}a","a\u{2066}א\u{2069} \t","1א ()  ","אב (123)\n","a\u{202e}123 \u{202c}z"] {
    for base in 0..=1 {
        let p=resolve(text,Some(base));
        for variant in 0..8 {
            let n=p.original.len();
            let start=if variant==7 && n>1{1}else{0};
            let hyphen=if variant==5 && n>0{Some((n-1,3))}else{None};
            let places=if variant==6{n.saturating_sub(2)}else{usize::MAX};
            let mut order=VisualOrder::new(start..n,base,hyphen).with_kept_spaces(variant==4).with_trailing_places(places);
            if variant%3!=0 {order=order.with_paint_positions(variant%3==1)}
            let mut steps=1;
            while !order.step(&p){steps+=1}
            let mut seq=vec![start as u32,(n-start) as u32,base as u32,hyphen.map_or(u32::MAX,|x|x.0 as u32),3,
                (variant%3!=0) as u32,(variant%3==1) as u32,places as u32,(variant==4) as u32,steps,
                order.level_reads as u32,order.result.order.len() as u32];
            for j in start..n {seq.extend([p.original[j] as u32,p.levels[j].unwrap_or(255) as u32,order.result.levels[j-start].unwrap_or(255) as u32]);}
            seq.extend(order.result.order.iter().map(|&i|i as u32));
            emit(&seq);
        }
    }
}
