        let tables=snapshot.tables();
        let origin=origins(&tables);
        for (i,item) in tables.items.iter().enumerate(){
            let node=item.node;
            if !snapshot.takes_input(node.node){ continue }
            let mut rows=[crate::k::CCProbe::default();49];
            let n=crate::k::cc_probes(origin[2*i],origin[2*i+1],node.width,node.height,&mut rows).unwrap();
            let rows=&mut rows[..n as usize];
            for row in &mut *rows {
                let at=(row.x,row.y);
                row.here=hit(snapshot,ids,at);
                row.there=hit(other,other_ids,at);
            }
            if let Some(row)=rows.get(crate::k::cc_first_hit(rows).unwrap() as usize){
                let control=lookup(ids,node.node).unwrap();
                return Some(format!("hit at {:?} around {name} control {control}: {} here, {} on the other host",(row.x,row.y),row.here,row.there));
            }
        }
    }
    None
    }
}
