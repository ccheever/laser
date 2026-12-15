            let (kind,instance)=match n {
                Node::Let{..}=>(0,0),
                Node::WithStyle{..}=>(1,0),
                Node::Element{instance,..}=>(2,*instance),
                Node::When{tag,..}|Node::Each{tag,..}|Node::Match{tag,..}|Node::MatchArms{tag,..}=>
                    (3,cl_ffi::ffi::cl_sharing_route(&self.sharing.regions,*tag,outer.1).unwrap()),
                _=>(4,0)
            };
            let mut dst=[0;2];
            let status=cl_ffi::ffi::cl_sharing_nodes(kind,outer.1,self.sharing.instance,instance,
                *next_order as u64,self.cx.stops_at_refusal() && !self.errors.is_empty(),&mut dst).unwrap();
            if status==4 {break}
            self.sharing.instance=dst[0];
            if status==3 {
                let result=match n {
                    Node::Let{name,value,body,span}=>self.lower_let_node(name,value,body,*span,parent,arm,next_order,scope,locals,parent_tag),
                    Node::WithStyle{attrs,body,..}=>self.lower_with_style_node(attrs,body,parent,arm,next_order,scope,locals,parent_tag),
                    _=>unreachable!()
                };
                if let Err(e)=result {self.errors.push(e);}
                continue;
            }
            *next_order+=1;
            if status==1 {
                self.errors.push(crate::expr::members(*next_order-1,n.span()).unwrap_err());
                break;
            }
            assert_eq!(status,0);
            let order=dst[1];
