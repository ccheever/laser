        let answer=self.tree.find_by_test_id(test_id);
        let mut nodes=Vec::new();
        let mut tree=Vec::new();
        for row in self.tree.preorder_nodes() {
            let node=self.node(row.id).unwrap();
            let id=node.props.str(exact_kernel_style::PropId::TestId);
            let text=node.props.str(exact_kernel_style::PropId::Text);
            tree.push((row.id,row.children()));
            nodes.push(serde_json::json!([row.id,id,text]));
        }
        let value=answer.first().and_then(|k|self.node(*k)).and_then(|n|n.props.str(exact_kernel_style::PropId::Text));
        crate::record(serde_json::json!(["lookup",test_id,nodes,answer,value,self.tree.roots(),tree]));
        answer
