impl<'a> AnatomyView<'a> {
    fn label(&self, id: &str) -> Option<(&'a Expr,Vec<String>)> {
        let key=self.names.iter().position(|s| s==id).unwrap_or(self.names.len());
        let key=u32::try_from(key).unwrap();
        let mut dst=vec![0;self.payload.len()+1];
        let n=cl_ffi::cl_anatomy_label(&self.data,&self.payload,key,&mut dst).unwrap();
        if n==0 { return None; }
        let Node::Element {positional,..}=self.nodes[dst[0] as usize].unwrap() else { unreachable!() };
        Some((&positional[0],dst[1..n as usize].iter().map(|&i|self.names[i as usize].clone()).collect()))
    }
}
