            let mut rects=vec![];
            let mut names=vec![];
            for (name,xywh,pivot) in &s.rects{
                let first=names.len();
                names.extend(name.as_bytes());
                rects.extend([first as u32,names.len()as u32]);
                rects.extend(*xywh);
                rects.extend(pivot.map(|v|v as u32));
            }
            let [cols,rows]=s.grid.unwrap_or_default();
            let format=|dst:&mut[u8]|ab_bridge::ab_shape(kind as u32,sampling as u32,manifest.layer,cols,rows,s.grid.is_some(),
                s.whole.unwrap_or("").as_bytes(),&names,&rects,dst).unwrap()as usize;
            let mut shape=vec![0;format(&mut [])];
            let len=format(&mut shape);
            shape.truncate(len);
            ab_bridge::ab_asset_key(&shape,p.as_bytes(),bytes,kind as u32,inputs.hz,packed).unwrap()
