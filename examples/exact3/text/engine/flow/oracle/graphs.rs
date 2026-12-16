// Keep the original scalar stream stable. Exercise an independent item
// grammar with different boundaries, styles and ranges for every seed.
fn graph(n: usize, styles: &[TextStyle]) {
    let seed=(n as u64+1).wrapping_mul(0x9e3779b97f4a7c15);
    let z=LayoutUnit::ZERO;
    let key=|index| NodeKey {index,generation:9};
    macro_rules! compose_graph {
        ($m:ident) => {{
            use $m::ItemKind::*;
            let mut v=$m::Items::default();
            let mut s=seed;
            let mut pick=|k:usize|step(&mut s)%k;
            let ranges=[0..0,3..9,5..2,5..5,0..2,2..3];
            if pick(5)==0 {
                v.push(EmptyInline{decorated:pick(2)==0},ranges[pick(6)].clone(),pick(2));
            }
            v.push_text(["","a","a ","\r\n","文 "][pick(5)],0,pick(2));
            for i in 0..1+pick(3) {
                let node=key(i as u32);
                v.push(InlineBoxStart{node,direction:Direction::Ltr,continuation:false,
                    padding_start:z,border_start:z,margin_start:z,vertical_align:Default::default(),
                    paint_only:pick(2)==0},2..2,pick(2));
                v.push_text([" "," "," ","\n","e\t","\u{85}","x",""][pick(8)],2,pick(2));
                let end=if pick(9)==0 {key(8)} else {node};
                v.push(InlineBoxEnd{node:end,padding_end:z,border_end:z,margin_end:z},
                       ranges[pick(6)].clone(),pick(2));
            }
            v.push_text([" b","b","z","\u{2029}b"][pick(4)],9,pick(2));
            v.clone()
        }}
    }
    let left=compose_graph!(original);
    let right=compose_graph!(items);
    assert_eq!(left.text(),right.text());
    assert_eq!(format!("{:?}",left.items()),format!("{:?}",right.items()));
    compare_flow(&left,&right,styles,n);
}

fn large() {
    let len=i32::MAX as usize+1;
    for dirty in [false,true] {
        let mut bytes=vec![if dirty {b' '} else {b'x'};len];
        bytes[len-1]=b'x';
        let input=String::from_utf8(bytes).unwrap();
        let expected=stock::collapse_normal(&input);
        let actual=flow::collapse_normal(&input);
        assert!(expected==actual);
        assert_eq!(matches!(expected,Cow::Owned(_)),dirty);
        assert_eq!(matches!(actual,Cow::Owned(_)),dirty);
        println!("{} {}",input.len(),actual.len());
    }
}
