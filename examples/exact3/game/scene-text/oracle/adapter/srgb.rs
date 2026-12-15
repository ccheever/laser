        let hex:&str=match &v.v { V::Color(s)=>s,_=>"" };
        let mut dst=[0;4];
        let count=st_k::st_color(hex.as_bytes(),n,matches!(self.desc.node(item),Node::Leaf(1)),self.near.has(Seed::ColourOfFour),&mut dst).unwrap();
        match count {
            -1=>self.kind_fault(v,path,"hex digits".into()),
            -3|-4=>{
                let n=-count;
        let written = ["`#rrggbb`", "`#rrggbb` or `#rrggbbaa`"][(n == 4) as usize];
                let fault = Fault::new(
                    "K-unit",
                    format!("a colour of {n} bytes is written {written}"),
                    format!("write the colour in hex, {written}"),
                );
                return self.fail(v.at, path, fault.expected(written));
            }
            _=>self.put(out,&dst[..count as usize]),
        }
    }
