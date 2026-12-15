impl Kind {
    /// Name from the K kind table.
    pub fn name(self)->&'static str{
        static NAMES:std::sync::OnceLock<[String;9]>=std::sync::OnceLock::new();
        &NAMES.get_or_init(||std::array::from_fn(|i|{
            let mut dst=[0;16];
            let n=laser_forma::forma_kind_name(i as u32,&mut dst).unwrap();
            String::from_utf8(dst[..n as usize].to_vec()).unwrap()
        }))[self as usize]
    }
    /// Decode the tag returned by K.
    pub fn parse(name:&str)->Option<Self>{
        [Self::Color,Self::Length,Self::Number,Self::BoxShadow,Self::TextShadow,Self::Duration,Self::Easing,Self::Type,Self::Family]
            .get(laser_forma::forma_kind_parse(name.as_bytes()).unwrap() as usize).copied()
    }
}
pub(crate) fn num(n:f64)->String{
    let mut dst=[0;350];
    let n=laser_forma::forma_number(n.to_bits(),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
