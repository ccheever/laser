fn bytes(f:fn(&mut [u8])->Result<u32,flex_k::LaserError>)->String{
    let mut dst=vec![0;f(&mut []).unwrap() as usize];
    assert_eq!(f(&mut dst).unwrap() as usize,dst.len());
    String::from_utf8(dst).unwrap()
}

pub fn moved()->String{bytes(flex_k::fx_edges_moved)}

pub fn differing(table:&str)->usize{
    let fixture;
    let table=if table==TABLE{
        fixture=bytes(flex_k::fx_edges_table);
        assert_eq!(fixture,TABLE);
        &fixture
    }else{table};
    let read=|at,item|{
        let mut q=[0;17];
        flex_k::fx_edges_read(table.as_bytes(),at,item,&mut q).unwrap();
        assert_ne!(q[0],0);
        q
    };
    let px=|x|LengthValue::Px(f32::from_bits(x));
    let (mut at,mut count)=(0,0);
    loop{
        let mut p=read(at,0);
        if p[0]==3{return count as usize;}
        let mut parent=BoxStyle{
            display:Display::Flex,
            flex_direction:[FlexDirection::Row,FlexDirection::RowReverse,
                FlexDirection::Column,FlexDirection::ColumnReverse][p[2] as usize],
            ..Default::default()
        };
        let a=p[13] as usize;
        parent.size[a]=px(p[9]);
        parent.size[p[14] as usize]=px(p[10]);
        let mut items=vec![];
        let mut measured=vec![];
        while p[0]==2{
            let c=read(p[1],1);
            let mut item=BoxStyle{display:Display::Flex,box_sizing:BoxSizing::BorderBox,
                flex_basis:px(c[9]),flex_grow:f32::from_bits(c[4]),flex_shrink:f32::from_bits(c[5]),
                ..Default::default()};
            item.padding[p[15] as usize]=px(c[10]);
            if c[16]&1!=0{item.min_size[a]=px(c[11]);}
            if c[16]&2!=0{item.max_size[a]=px(c[12]);}
            measured.push(c[8]);
            items.push(item);
            p[..2].copy_from_slice(&c[..2]);
        }
        at=p[1];
        let mut phase=0;
        loop{
            let factory:SolverFactory=[flex_factory,general_flex_factory][phase as usize];
            let (tree,root)=support::flat(parent.clone(),&items);
            let (t,_)=support::run(tree,root,ConstraintSpace::default(),factory,1);
            let sizes:Vec<_>=t.fragments[t.root.0 as usize].children.iter().map(|c|{
                let s=t.fragments[c.fragment.0 as usize].size;
                [s.width,s.height][a].raw() as u32
            }).collect();
            let mut q=[0;2];
            flex_k::fx_edges_differing(&measured,&sizes,phase,count,&mut q).unwrap();
            count=q[1];
            phase=q[0];
            if phase==0{break;}
        }
    }
}
fn main(){
    assert_eq!(flex_k::fx_edges_accept(differing(TABLE) as u32,differing(&moved()) as u32).unwrap(),1);
}
