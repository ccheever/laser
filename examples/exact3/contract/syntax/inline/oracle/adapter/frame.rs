impl Ctx<'_> {
    fn current(&self, i:usize)->u64 {
        self.output.at(*self.output.fields(self.frames).last().unwrap(),i)
    }
    fn caller(&self)->u32 {self.current(2).try_into().unwrap()}
    fn nested(&mut self,nodes:&[Node])->Result<Vec<Node>,SyntaxError>{
        let d=&self.output;
        let vars=d.get::<Vec<(String,Expr)>>(self.current(5)).into_iter().collect();
        let names=d.get::<Vec<String>>(self.current(6)).into_iter().collect();
        let aliases=d.get::<Vec<(String,String)>>(self.current(7)).into_iter().collect();
        let mut env=Subst::new(&vars,self.records).with_value_only(&names).with_resources(&aliases);
        let result=inline_nodes(nodes,&mut env,self);
        self.output.run(88,self.frames,0,0);
        result
    }
}
