use gd_native::geo::ffi;

fn pair(v: u64) -> [LayoutUnit; 2] {
    [LayoutUnit::from_raw(v as i32), LayoutUnit::from_raw((v >> 32) as i32)]
}

pub(crate) fn sides([top,right,bottom,left]: [LayoutUnit; 4]) -> LayoutSides {
    LayoutSides { top, right, bottom, left }
}

pub(crate) fn logical_edges<T: Copy>(w: Writing, values: [T;4]) -> [[T;2];2] {
    [0,1].map(|axis| {
        let ids=ffi::gd_edges_bits(w.mode as u32,w.direction as u32,axis,0,1,2,3).unwrap();
        [values[ids as u32 as usize],values[(ids >> 32) as usize]]
    })
}

pub(crate) fn logical_sides(w: Writing, s: LayoutSides) -> [[LayoutUnit; 2]; 2] {
    [0,1].map(|axis| pair(ffi::gd_edges_bits(w.mode as u32,w.direction as u32,axis,
        s.top.raw(),s.right.raw(),s.bottom.raw(),s.left.raw()).unwrap()))
}

pub(crate) fn logical_size(w: Writing, s: LayoutSize) -> [LayoutUnit; 2] {
    pair(ffi::gd_size_bits(w.mode as u32,0,s.width.raw(),s.height.raw()).unwrap())
}

pub(crate) fn physical_size(w: Writing, s: [LayoutUnit; 2]) -> LayoutSize {
    let [width,height]=pair(ffi::gd_size_bits(w.mode as u32,1,s[0].raw(),s[1].raw()).unwrap());
    LayoutSize { width,height }
}

pub(crate) fn physical_offset(w: Writing, p: [LayoutUnit;2], c: [LayoutUnit;2], o: [i64;2]) -> LayoutPoint {
    let [x,y]=pair(ffi::gd_point_bits(w.mode as u32,w.direction as u32,p[0].raw(),p[1].raw(),
        c[0].raw(),c[1].raw(),o[0],o[1]).unwrap());
    LayoutPoint { x,y }
}

pub(crate) fn union(a: LayoutRect,b: LayoutRect,o: LayoutPoint) -> LayoutRect {
    let [[x,y],[width,height]]=[0,1].map(|part| pair(ffi::gd_rect_bits(part,
        a.x.raw(),a.y.raw(),a.width.raw(),a.height.raw(),b.x.raw(),b.y.raw(),b.width.raw(),
        b.height.raw(),o.x.raw(),o.y.raw()).unwrap()));
    LayoutRect {x,y,width,height}
}

pub(crate) fn border_box(s: LayoutSize) -> LayoutRect {
    let [[x,y],[width,height]]=[2,3].map(|part| pair(ffi::gd_rect_bits(part,
        0,0,s.width.raw(),s.height.raw(),0,0,0,0,0,0).unwrap()));
    LayoutRect {x,y,width,height}
}

fn encode_alignment(value: GridAlignment) -> u32 {
    use GridAlignment::*;
    match value {
        Standard(a) => (a as u32) << 8,
        Safe(a) => 1 | ((a as u32) << 8),
        SelfStart{safe} => 2 | ((safe as u32) << 16),
        SelfEnd{safe} => 3 | ((safe as u32) << 16),
        Left{safe} => 4 | ((safe as u32) << 16),
        Right{safe} => 5 | ((safe as u32) << 16),
    }
}

pub(crate) fn item_alignment(p: &BoxStyle,c: &BoxStyle,axis: usize) -> (AlignSelf,bool) {
    let bits=ffi::gd_item_bits(p.writing.mode as u32,p.writing.direction as u32,
        c.writing.mode as u32,c.writing.direction as u32,u32::try_from(axis).expect("grid axis overflow"),
        p.align_items as u32,c.align_self as u32,
        encode_alignment(c.grid_item.justify_self),encode_alignment(c.grid_item.align_self),
        encode_alignment(p.grid_container.justify_items),encode_alignment(p.grid_container.align_items)).unwrap();
    (crate::style::decode(bits as u32 & 255),bits >> 8 != 0)
}

impl ItemGeometry {
    fn gd_margin_mask(&self,axis: usize) -> u32 {
        let [a,b]=self.margin[axis];
        a.is_some() as u32 | ((b.is_some() as u32) << 1)
    }

    pub fn baseline(&self,p: Writing,axis: usize,size: LayoutUnit,lines: Baselines) -> Option<(LayoutUnit,bool)> {
        let c=self.space.writing;
        let mask=lines.first.is_some() as u32 | ((lines.last.is_some() as u32) << 1);
        let bits=ffi::gd_baseline_bits(u32::try_from(axis).expect("grid axis overflow"),self.align[axis] as u32,self.gd_margin_mask(axis),
            p.mode as u32,p.direction as u32,c.mode as u32,c.direction as u32,mask,
            lines.first.unwrap_or_default().raw(),lines.last.unwrap_or_default().raw(),size.raw()).unwrap();
        (bits & (1<<32)!=0).then_some((LayoutUnit::from_raw(bits as i32),bits & (1<<33)!=0))
    }

    pub fn offset(&self,axis: usize,child_size: LayoutUnit) -> i64 {
        let [a,b]=self.margin[axis];
        ffi::gd_offset_bits(u32::try_from(axis).expect("grid axis overflow"),self.align[axis] as u32,self.safe[axis] as u32,
            self.gd_margin_mask(axis),a.unwrap_or_default().raw(),b.unwrap_or_default().raw(),
            self.origin[axis],self.size[axis].raw(),child_size.raw()).unwrap() as i64
    }
}
