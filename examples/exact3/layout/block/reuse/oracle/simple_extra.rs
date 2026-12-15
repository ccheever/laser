#[test]
fn eligibility_edges(){
    let mut tree=SimpleTree::default();
    let node=tree.insert(None,BoxStyle::default());
    let child=[node];
    for display in [Display::Inline,Display::None,Display::Block,Display::FlowRoot,Display::InlineBlock,Display::Flex,
        Display::InlineFlex,Display::Grid,Display::InlineGrid,Display::GridLanes,Display::InlineGridLanes,Display::Table]{
        let s=BoxStyle{display,..Default::default()};
        child_solver_for(&s);
        for depth in [0,11,12,13]{
            for flags in 0..64{
                let mut i=tree.node_info(node);
                i.style=&s;
                i.has_leaf=flags&1!=0;
                i.has_text=flags&2!=0;
                i.children=if flags&4==0{&[]}else{&child};
                simple_child_ok(&tree,node,&i,depth,flags&8!=0,flags&16!=0,flags&32!=0);
                reusable_child_style_ok(&s,&i);
            }
        }
    }
    for axis in 0..2{
        for overflow in [Overflow::Hidden,Overflow::Clip,Overflow::Visible,Overflow::Scroll,Overflow::Auto]{
            for pos in [Position::Static,Position::Absolute,Position::Fixed,Position::Relative]{
                let mut s=BoxStyle{display:Display::Block,position:pos,..Default::default()};
                s.overflow[axis]=overflow;
                let mut i=tree.node_info(node);i.style=&s;i.children=&child;
                let p=ConstraintSpace{available:[Available::Definite(Z),Available::MaxContent],..Default::default()};
                pass(&parent_row(&i,&p,false),!s.is_scroll_container()&&s.overflow.iter().all(|v|matches!(v,Overflow::Visible|Overflow::Clip)));
                simple_child_ok(&tree,node,&i,11,true,true,true);
                simple_pos(&s);
            }
        }
    }
    for tag in [LeafSizing::BlockText,LeafSizing::Button,LeafSizing::Intrinsic,LeafSizing::Block{em:[1,2]},LeafSizing::Replaced{ratio_from_host:false}]{
        let s=BoxStyle{display:Display::Block,leaf_sizing:tag,..Default::default()};
        let mut i=tree.node_info(node);i.style=&s;i.has_leaf=true;
        for allow in [true,false]{
            simple_child_ok(&tree,node,&i,0,true,true,allow);
            let mut r=info_row(7,&i,0,true,true,allow);
            r[31]=1;
            pass(&r,allow&&!s.leaf_sizing.is_replaced()&&!matches!(s.leaf_sizing,LeafSizing::Block{..}));
        }
    }
}
