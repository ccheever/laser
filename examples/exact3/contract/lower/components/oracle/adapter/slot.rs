        let def=self.components.active_def;
        let mut row=[0;4];
        match cl_ffi::ffi::cl_components_slot(def.is_some(),def.map_or(0,|d|d.0),parent.map_or(0,|p|p.0),
            arm.map_or(0,|a|a.0),order,&mut row).unwrap() {
            1=>return component_error(0,"","",span),
            0=>self.b.component_slot(ComponentSlotsRow {
                def:ComponentDefsId(row[0]), parent:parent.map(|_|NodesId(row[1])),
                arm:arm.map(|_|ArmsId(row[2])),order:row[3]
            }),
            _=>panic!("slot storage")
        };
        Ok(())
    }
}

fn component_error<T>(code:u32,name:&str,prop:&str,span:Span)->Result<T,LowerError>{

    let mut dst=vec![0;name.len()+prop.len()+128];
    let n=cl_ffi::ffi::cl_components_failure(code,name.as_bytes(),prop.as_bytes(),&mut dst).unwrap();
    let mut bytes=vec![0;dst.len()+24];
    let mut words=[0;9];
    let origins=[span];
    let coords=[span.source_id,span.line,span.col,span.end_col,u32::MAX];
    let source=cl_ffi::ffi::cl_components_diagnostic(1,0,code,&coords,&dst[..n as usize],&mut words,&mut bytes).unwrap();
    let string=|a:usize,b:usize|std::str::from_utf8(&bytes[words[a] as usize..words[b] as usize]).unwrap();
    let id=["lower-uninlined-use","lower-missing-prop","lower-action-prop","lower-unknown-action"]
        .into_iter().find(|id|*id==string(0,1)).unwrap();
    err(id,string(2,3),origins[source as usize])
}

