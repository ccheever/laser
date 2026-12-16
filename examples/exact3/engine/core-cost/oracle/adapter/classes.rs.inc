fn lookup(slots: &mut [u64], raw: u32) -> Option<u32> {
    let found = crate::k::base_map64(slots, raw.into(), 0, 0).unwrap();
    match found >> 32 {
        0 => None,
        1 => Some(found as u32),
        _ => panic!("invalid ordinal table"),
    }
}

impl Identities {
    fn see(&mut self, t: &Tables) -> (Vec<u32>,Vec<u64>) {
        let n = t.items.len();
        let mut items = Vec::with_capacity(n * 3);
        let mut children = vec![];
        for item in &t.items {
            items.extend([
                item.node.node,
                children.len() as u32,
                item.children.len() as u32,
            ]);
            children.extend_from_slice(&item.children);
        }
        let used = self.history.len();
        let words = crate::k::cc_capacity(self.map.len().try_into().unwrap(),
            used.try_into().unwrap(), n.try_into().unwrap()).unwrap();
        assert_ne!(words, u32::MAX);
        let fresh = words as usize != self.map.len();
        self.map.resize(words as usize, 0);
        self.history.resize(used + n, 0);
        let mut order = vec![0; n];
        let mut index=vec![0;4*n];
        let result = crate::k::cc_walk(
            fresh,
            &t.roots,
            &items,
            &children,
            used as u32,
            &mut self.history,
            &mut self.map,
            &mut index,
            &mut vec![0; n],
            &mut order,
        )
        .unwrap();
        assert_ne!(result, u64::MAX, "invalid frame");
        self.history.truncate((result >> 32) as usize);
        order.truncate(result as u32 as usize);
        (order,index)
    }
}
fn pack(lines: &[String]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = vec![];
    let mut offsets = vec![0];
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        offsets.push(bytes.len().try_into().unwrap());
    }
    (bytes, offsets)
}
pub(crate) fn sort(lines: &mut Vec<String>) {
    let (b, o) = pack(lines);
    let mut order = vec![0; lines.len()];
    assert!(crate::k::cc_sort(&b, &o, &mut order, &mut vec![0; lines.len()]).unwrap());
    *lines = order
        .into_iter()
        .map(|i| std::mem::take(&mut lines[i as usize]))
        .collect();
}
pub(crate) fn difference(a: &[String], b: &[String]) -> Option<usize> {
    let (x, l) = pack(a);
    let (y, r) = pack(b);
    let i = crate::k::cc_difference(&x, &l, &y, &r).unwrap();
    (i != u32::MAX).then_some(i as usize)
}
fn origins(t:&Tables)->Vec<f32>{
    let n=t.items.len();
    let mut items=Vec::with_capacity(n*3);
    let mut xy=Vec::with_capacity(n*2);
    let mut children=vec![];
    for item in &t.items {
        items.extend([item.node.node,u32::try_from(children.len()).unwrap(),item.children.len().try_into().unwrap()]);
        children.extend_from_slice(&item.children);
        xy.extend([item.node.x,item.node.y]);
    }
    let mut dst=vec![0.;n*2];
    assert!(crate::k::cc_origins(&t.roots,&items,&children,&xy,&mut vec![0;4*n],&mut vec![0;n],&mut dst).unwrap());
    dst
}

pub(crate) fn frames(a:&[(Tables,String)],b:&[(Tables,String)])->Result<Class,String>{
    let (left,right)=(a.len().try_into().unwrap(),b.len().try_into().unwrap());
    let mut scenes=Frames::default();
    let (mut i,mut worst,mut completion)=(0usize,0,3);
    let mut why=String::new();
    let mut buf=Vec::new();
    loop {
        let (x,y)=if completion==3 {
            (a.get(i).map_or("",|x|x.1.as_str()),b.get(i).map_or("",|x|x.1.as_str()))
        } else { (why.as_str(),"") };
        buf.resize(64+x.len()+y.len(),0);
        let tag=crate::k::cc_frame(left,right,i.try_into().unwrap(),worst,completion,
                                    x.as_bytes(),y.as_bytes(),&mut buf).unwrap();
        assert_ne!(tag,u64::MAX);
        match tag as u32 {
            0=>return Ok(Class::Equal),
            1=>return Ok(Class::Unit),
            2=>{buf.truncate((tag>>32) as usize);return Err(String::from_utf8(buf).unwrap())},
            3=>{
                let (class,msg)=scenes.compare(&a[i].0,&b[i].0);
                completion=class as u32;
                why=msg;
            },
            v @ (4|5)=>{worst=v-4;completion=3;i+=1},
            _=>unreachable!()
        }
    }
}
