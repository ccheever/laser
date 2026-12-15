    while let Node::Record(_,_,form,members)=desc.node(node){
        if !st_k::st_transparent(*form as u32,members.len().try_into().unwrap()).unwrap(){break}
        node=members[0].node;
    }
    node
}
