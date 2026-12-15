from pathlib import Path

def instrument(src):
    path=src/'oof.rs'
    x=path.read_text()
    def before(old,code):
        nonlocal x
        assert x.count(old)==1,old
        x=x.replace(old,code+'\n'+old)
    before('        if !contains {\n            if let Some(entry)', '''        let has_cb=inherited.is_some_and(|e|e.containing_block.is_some());
        emit(1,&[inherited.is_some() as i64,has_cb as i64,(ctx.tree.style(ctx.node).position!=Position::Static) as i64,
            (style.position==Position::Fixed) as i64,root as i64,ctx.tree.parent(ctx.node).is_none() as i64,(style.position==Position::Absolute) as i64],
            &[establishes as i64,contains as i64,(establishes && style.position==Position::Absolute && !has_cb) as i64]);''')
    before('        let writing = self.geometry.as_ref().unwrap().writing;', '        let flow_in=projection(self,index,f_size,f_baselines,style);')
    before('        let mut offset = flow;', '''        let mut expected=vec![raw(flow.x),raw(flow.y)];
        expected.extend_from_slice(&bl(self.baselines.first)[1..]);
        expected.extend_from_slice(&bl(self.baselines.last)[1..]);
        let order=logical_edges(writing,[0,1,2,3]);
        let mut margins=[0;4];
        for axis in 0..2 { for side in 0..2 { margins[order[axis][side]]=raw(geometry.margin[axis][side].unwrap_or_default()); } }
        expected.extend(margins);
        emit(2,&flow_in,&expected);''')
    before('        let container = self.logical_size();','''        let mut expected=[raw(size.width),raw(size.height),proof as i64,0,0,0,0,0];
        if let [Some(x),Some(y)]=spans{
            let span=[unit(x[1]-x[0]),unit(y[1]-y[0])];
            let off=physical_offset(geometry.writing,self.logical_size(),span,[raw(geometry.start[0])+x[0],raw(geometry.start[1])+y[0]]);
            let size=physical_size(geometry.writing,span);
            expected[3..].copy_from_slice(&[1,raw(off.x),raw(off.y),raw(size.width),raw(size.height)]);
        }
        emit(3,&publication(self),&expected);''')
    base=Path('frame/oracle')
    path.write_text(x+'\n'+(base/'inputs.rs').read_text()+'\n'+(base/'harvest.rs').read_text())
