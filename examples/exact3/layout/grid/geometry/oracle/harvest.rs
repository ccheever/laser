// Appended to a scratch copy of the grid crate root for private item access.
// The modules under test come byte for byte from the Rust pin.
fn directions() -> impl Iterator<Item = Writing> {
    use WritingMode::*;
    [HorizontalTb, VerticalRl, VerticalLr, SidewaysRl, SidewaysLr]
        .into_iter()
        .flat_map(|mode| [Direction::Ltr, Direction::Rtl].map(|direction| Writing { mode, direction }))
}

fn style_cases() {
    {
        use AlignItems::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline] {
            println!("as_self\t{}\t{}", v as u32, as_self(v) as u32);
        }
    }
    {
        use JustifyContent::*;
        for v in [Normal, FlexStart, FlexEnd, Start, End, Center, SpaceBetween, SpaceAround, SpaceEvenly, Stretch] {
            println!("justify_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    {
        use AlignContent::*;
        for v in [Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, SpaceBetween, SpaceAround, SpaceEvenly, Baseline, LastBaseline] {
            println!("align_content\t{}\t{}", v as u32, ContentAlign::from(v) as u32);
        }
    }
    use AlignSelf::*;
    use GridAlignment::*;
    let choices = [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline];
    let mut cases = vec![];
    for value in choices {
        cases.push((0, value, false, Standard(value)));
        cases.push((1, value, false, Safe(value)));
    }
    for safe in [false, true] {
        cases.push((2, Auto, safe, SelfStart { safe }));
        cases.push((3, Auto, safe, SelfEnd { safe }));
        cases.push((4, Auto, safe, Left { safe }));
        cases.push((5, Auto, safe, Right { safe }));
    }
    for (tag, own, safe, alignment) in cases {
        for fallback in choices {
            if alignment != Standard(Auto) && fallback != Center { continue; }
            for axis in 0..2 {
                print!("alignment\t{tag}\t{}\t{}\t{}\t{axis}\t", own as u32, safe as u8, fallback as u32);
                for parent in directions() {
                    for child in directions() {
                        let (resolved, safe) = resolve_alignment(alignment, fallback, axis, parent, child);
                        print!("{:02x}", resolved as u8 + ((safe as u8) << 4));
                    }
                }
                println!();
            }
        }
    }
}

fn main() {
    style_cases();
    axes_cases();
    item_cases();
}

fn pack(a: LayoutUnit, b: LayoutUnit) -> u64 {
    a.raw() as u32 as u64 | ((b.raw() as u32 as u64) << 32)
}

fn axes_cases() {
    use LayoutUnit as U;
    let u=U::from_raw;
    for writing in directions() {
        let mode=writing.mode as u32;
        let dir=writing.direction as u32;
        let edges=logical_sides(writing, sides([17,-31,43,59].map(u)));
        for (axis,[a,b]) in edges.into_iter().enumerate() {
            println!("edges_bits\t{mode}\t{dir}\t{axis}\t17\t-31\t43\t59\t{}",pack(a,b));
        }
        if dir==0 {
            let [a,b]=logical_size(writing,LayoutSize{width:u(-37),height:u(91)});
            let p=physical_size(writing,[u(-37),u(91)]);
            println!("size_bits\t{mode}\t0\t-37\t91\t{}",pack(a,b));
            println!("size_bits\t{mode}\t1\t-37\t91\t{}",pack(p.width,p.height));
        }
        for (i,b) in [(-7,11),(4_294_967_299,-4_294_967_300)] {
            let p=physical_offset(writing,[u(231),u(67)],[u(44),u(89)],[i,b]);
            println!("point_bits\t{mode}\t{dir}\t231\t67\t44\t89\t{i}\t{b}\t{}",pack(p.x,p.y));
        }
    }
    for [ax,ay,aw,ah,bx,by,bw,bh,dx,dy] in [
        [3,7,40,50,-2,10,60,20,-20,25],
        [-5,16,49,37,22,-6,38,51,40,-26],
        [0,7,1,2,77,80,0,4,7,11],
        [-2,-3,4,6,8,9,2,-1,-23,70],
        [i32::MIN,17,4,6,i32::MAX,i32::MIN,2,4,i32::MAX,-27],
    ] {
        let a=LayoutRect{x:u(ax),y:u(ay),width:u(aw),height:u(ah)};
        let b=LayoutRect{x:u(bx),y:u(by),width:u(bw),height:u(bh)};
        let r=union(a,b,LayoutPoint{x:u(dx),y:u(dy)});
        let h=border_box(LayoutSize{width:u(aw),height:u(ah)});
        for (part,answer) in [pack(r.x,r.y),pack(r.width,r.height),pack(h.x,h.y),pack(h.width,h.height)].into_iter().enumerate() {
            println!("rect_bits\t{part}\t{ax}\t{ay}\t{aw}\t{ah}\t{bx}\t{by}\t{bw}\t{bh}\t{dx}\t{dy}\t{answer}");
        }
    }
    let mut item=ItemGeometry {
        align:[AlignSelf::Normal;2],safe:[false;2],margin:[[None;2];2],
        space:ConstraintSpace::default(),origin:[0;2],size:[U::ZERO;2],fit_inline:false
    };
    use AlignSelf::*;
    for axis in 0..2 {
        for (k,align) in [Auto, Normal, Stretch, Start, End, FlexStart, FlexEnd, Center, Baseline, LastBaseline].into_iter().enumerate() {
            item.align[axis]=align;
            for (margins,safe,child) in [(3,false,12),(3,true,92),(3,false,92),(0,false,10),(1,true,8),(2,false,3),(2,true,102)] {
                item.margin[axis]=[(margins&1!=0).then_some(u(-11)),(margins&2!=0).then_some(u(7))];
                item.safe[axis]=safe;
                item.origin[axis]=if axis==0 { -4_294_967_299 } else { 109 };
                item.size[axis]=u(51);
                println!("offset_bits\t{axis}\t{k}\t{}\t{margins}\t-11\t7\t{}\t51\t{child}\t{}",safe as u8,item.origin[axis],item.offset(axis,u(child)) as u64);
            }
        }
        for (n,parent) in directions().enumerate() {
            for (j,child) in directions().enumerate() {
                let align=match j { 0=>Center,1..=4=>Baseline,_=>LastBaseline };
                let margins=if j==9 {1} else {3};
                item.align[axis]=align;
                item.margin[axis]=[Some(u(1)),(margins==3).then_some(u(2))];
                item.space.writing=child;
                let flags=(n+j)%4;
                let lines=Baselines{first:(flags&1!=0).then_some(u(-7)),last:(flags&2!=0).then_some(u(65))};
                let bits=item.baseline(parent,axis,u(101),lines).map_or(0,|(v,last)| v.raw() as u32 as u64 | (1<<32) | ((last as u64)<<33));
                println!("baseline_bits\t{axis}\t{}\t{margins}\t{}\t{}\t{}\t{}\t{flags}\t-7\t65\t101\t{bits}",align as u32,parent.mode as u32,parent.direction as u32,child.mode as u32,child.direction as u32);
            }
        }
    }
}

fn item_cases() {
    use GridAlignment::*;
    let mut parent=BoxStyle::default();
    let mut child=BoxStyle::default();
    let choices=[(Standard(AlignSelf::Auto),0), (Standard(AlignSelf::Center),7<<8),
                 (Safe(AlignSelf::End),1|(4<<8)),(SelfStart{safe:true},2|(1<<16)),
                 (SelfEnd{safe:false},3),(Left{safe:false},4),(Right{safe:true},5|(1<<16))];
    parent.align_items=AlignItems::FlexEnd;
    parent.writing=Writing{mode:WritingMode::VerticalRl,direction:Direction::Rtl};
    for (own,o) in choices {
        for (inherited,i) in choices {
            child.grid_item.justify_self=own;
            child.grid_item.align_self=inherited;
            parent.grid_container.justify_items=inherited;
            parent.grid_container.align_items=own;
            for axis in 0..2 {
                for v in [AlignSelf::Auto,AlignSelf::LastBaseline] {
                    child.align_self=v;
                    let (answer,safe)=item_alignment(&parent,&child,axis);
                    println!("item_bits\t1\t1\t0\t0\t{axis}\t5\t{}\t{o}\t{i}\t{i}\t{o}\t{}",v as u32,answer as u32 | ((safe as u32)<<8));
                }
            }
        }
    }
}
