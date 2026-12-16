use crate::style::{Dimension, Env};
use crate::PropId;
use laser_style as k;

// PUBLIC_LITERALS

/// The grammar of a projected SVG length attribute.
#[derive(Debug, Clone, Copy)]
pub struct AttributeLength {
    /// Lists are admitted for text positioning.
    pub list: bool,
    /// Extra marker keywords.
    pub keywords: &'static [&'static str],
}
impl AttributeLength {
    /// Read the kernel schema entry.
    pub fn of(prop: PropId) -> Option<Self> {
        const KEYS:[&str;6]=["left","center","right","top","center","bottom"];
        let a=k::ks_svg_attribute_snapshot(k::ks_svg_attribute_kind(prop as u32).unwrap()).unwrap();
        if a.first==u32::MAX {return None;}
        let keywords=&KEYS[a.first as usize..(a.first+a.count) as usize];
        let list=a.list!=0;
        Some(Self { list, keywords })
    }
    /// Check the supplied bytes.
    pub fn accepts(self, text: &str) -> bool {
        super::bridge::attribute(self, text)
    }
}
/// An authored SVG length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    /// User units.
    Units(f32),
    /// Percent of the applicable basis.
    Percent(f32),
}
impl Length {
    /// Parse an SVG length.
    pub fn parse(text: &str) -> Option<Self> {
        super::bridge::length(text)
    }
    /// Resolve a length in user units.
    pub fn resolve(self, basis: f32) -> f32 {
        super::bridge::resolve(&self.dimension(), basis)
    }
    /// Project the length into a kernel dimension.
    pub fn dimension(self) -> Dimension {
        let (percent, n) = match self {
            Self::Units(v) => (false, v),
            Self::Percent(v) => (true, v),
        };
        let d = k::ks_svg_to_dimension(percent, n.to_bits()).unwrap();
        let v = f32::from_bits(d.aBits);
        match d.tag {
            2 => Dimension::Points(v),
            3 => Dimension::Percent(v),
            _ => unreachable!(),
        }
    }
}
/// Nearest SVG viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport<'a> {
    /// Window environment.
    pub env: &'a Env,
    /// User width.
    pub width: f32,
    /// User height.
    pub height: f32,
}
pub(super) fn project(d: Option<&Dimension>) -> k::KsDimension {
    let mut v = k::KsDimension::default();
    v.tag = match d {
        None | Some(Dimension::Auto) => 0,
        Some(Dimension::Intrinsic(_)) => 1,
        Some(Dimension::Points(n)) => {
            v.aBits = n.to_bits();
            2
        }
        Some(Dimension::Percent(n)) => {
            v.aBits = n.to_bits();
            3
        }
        Some(Dimension::Calc(p, n)) => {
            v.aBits = p.to_bits();
            v.bBits = n.to_bits();
            4
        }
        Some(Dimension::Env(edge, n)) => {
            v.edge=*edge as u32;
            v.aBits = n.to_bits();
            5
        }
        Some(Dimension::Region(r, edge, n)) => {
            v.kind=*r as u32;v.edge=*edge as u32;
            v.aBits = n.to_bits();
            6
        }
        Some(Dimension::Segment(var,x,y,n)) => {
            v.kind=*var as u32;v.x=(*x).into();v.y=(*y).into();
            v.aBits = n.to_bits();
            7
        }
        Some(Dimension::Viewport(unit,n)) => {
            v.kind=*unit as u32;
            v.aBits = n.to_bits();
            8
        }
        Some(Dimension::Compare(_)) => {v.comparison=1;9},
    };
    v
}
impl Viewport<'_> {
    fn read(&self, mode: u32, mut d: Option<Dimension>, basis: f32, default: f32) -> Option<f32> {
        if let Some(Dimension::Compare(c))=&d {
            if c.node().is_none() { d=c.substituted(self.env); }
        }
        let c=match &d {Some(Dimension::Compare(c))=>Some(c), _=>None};
        let (tree,ctx,fields)=crate::style::calc::svg_projection(c,self.env);
        let mut pool=k::KsComparisonPool::default();
        let mut data=vec![0;tree.len()+2];
        let key=c.map_or(0,|v|v.identity() as u64);
        if key!=0 {
            let used=k::ks_comparison_insert(&mut pool,&mut data,key,&tree).unwrap();
            assert_eq!(used,data.len() as u64);
        }
        let vp=k::KsViewport{env:0,widthBits:self.width.to_bits(),heightBits:self.height.to_bits()};
        let e=k::KsEnv{topBits:fields[0],rightBits:fields[1],bottomBits:fields[2],leftBits:fields[3],
            cols:fields[4],rows:fields[5],regions:if self.env.regions.is_some(){12}else{u32::MAX},
            segments:36,..Default::default()};
        let mut raw=project(d.as_ref());
        // Constructed segment indices use the full u8 grid, even when
        // they exceed the narrower authored dimension wire format.
        if raw.tag==7 {
            let mut sample=[0];
            match k::ks_env_measure(&e,&fields,&raw,crate::style::env::linked(),false,&mut sample).unwrap() {
                0=>{raw.tag=2;raw.aBits=sample[0] as u32;}
                1=>raw.tag=0,
                _=>unreachable!(),
            }
        }
        let mut projection=vec![0;tree.len()];
        let mut stack=vec![0;(tree.len()/2).max(1)];
        let registration=k::KsComparison{entry:key as u32,generation:(key>>32) as u32};
        let op=k::ks_svg_viewport(vp,mode,d.is_some(),basis,default,&e,&raw,registration,pool,&data,&ctx,&fields,&mut projection,&mut stack).unwrap();
        match op>>32 {0=>None,1=>Some(f32::from_bits(op as u32)),_=>unreachable!()}
    }
    /// Normalized diagonal.
    pub fn diagonal(&self) -> f32 {
        k::ks_svg_diagonal(self.width, self.height).unwrap()
    }
    /// Horizontal coordinate.
    pub fn x(&self, d: Dimension) -> f32 {
        self.read(0, Some(d), 0., 0.).unwrap()
    }
    /// Vertical coordinate.
    pub fn y(&self, d: Dimension) -> f32 {
        self.read(1, Some(d), 0., 0.).unwrap()
    }
    /// Radial coordinate.
    pub fn d(&self, d: Dimension) -> f32 {
        self.read(2, Some(d), 0., 0.).unwrap()
    }
    /// Optional coordinate with default fraction.
    #[doc(hidden)]
    pub fn coord(&self, d: Option<Dimension>, default: f32, basis: f32) -> f32 {
        self.read(3, d, basis, default).unwrap()
    }
    /// A dimension with the given basis, preserving absence.
    pub fn resolve(&self, d: Dimension, basis: f32) -> Option<f32> {
        self.read(4, Some(d), basis, 0.)
    }
}
/// Resolve a length prop.
pub fn prop(text: Option<&str>, basis: f32) -> f32 {
    k::ks_svg_prop(text.is_some(), text.unwrap_or_default().as_bytes(), basis).unwrap()
}
