        let mut content=end;
        while content>start{
            let i=content-1;
            let c=self.flow.cells[i];
            let trailing=whitespace::phase_two(self.styles[self.flow.style(i)].white_space);
            match engine_k::te_end_place(c.ch() as u32,trailing as u32,content==end,c.is_place(),c.is_undecorated_empty()).unwrap(){
                0=>content-=1,1=>break,2=>return end,_=>unreachable!()
            }
        }
        content
