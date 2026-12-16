//! Rust value representations and calls into the K property owner.
use laser_motion as k;

// DECLARATIONS

fn name(s: k::MotionSpan) -> &'static str {
    &NAMES[s.first as usize..(s.first + s.count) as usize]
}
fn slot(p: u32) -> Option<Property> {
    match p {
        u32::MAX => None,
        27 => Some(Property::Layout),
        28 => Some(Property::D),
        _ => Some(Property::ALL[p as usize]),
    }
}
impl Property {
    // CONSTANTS
    pub(crate) fn from_slot(p: u32) -> Property {
        slot(k::motion_property_from_slot(p).unwrap()).unwrap()
    }
    /// Name in declarations.
    pub fn name(self) -> &'static str {
        name(k::motion_property_name(self as u32).unwrap())
    }
    /// CSS spelling.
    pub fn css_name(self) -> &'static str {
        name(k::motion_property_css_name(self as u32).unwrap())
    }
    /// Look up the author spelling.
    pub fn from_author_name(s: &str) -> Option<Property> {
        slot(k::motion_property_from_author_name(s.as_bytes()).unwrap())
    }
    /// Look up either spelling.
    pub fn from_name(s: &str) -> Option<Property> {
        slot(k::motion_property_from_name(s.as_bytes()).unwrap())
    }
    /// Decode a wire discriminant.
    pub fn from_wire(v: u8) -> Option<Property> {
        slot(k::motion_property_from_wire(v).unwrap())
    }
    /// Whether this property holds a color.
    pub fn is_color(self) -> bool {
        k::motion_property_is_color(self as u32).unwrap()
    }
    /// Whether this property allows a spring.
    pub fn springs(self) -> bool {
        k::motion_property_springs(self as u32).unwrap()
    }
    /// The number of channels.
    pub fn components(self) -> usize {
        k::motion_property_components(self as u32).unwrap() as usize
    }
    /// Identity value when defined.
    pub fn identity(self) -> Option<Value> {
        let n = k::motion_property_identity(self as u32).unwrap();
        n.present.then(|| Value::scalar(n.value))
    }
}

impl From<k::MotionValue> for Value {
    fn from(v: k::MotionValue) -> Self {
        let k::MotionValue { x, y, z, w, oklab } = v;
        Self { x, y, z, w, oklab }
    }
}
fn four(v: k::MotionFour) -> [f64; 4] {
    [v.x, v.y, v.z, v.w]
}
impl Value {
    /// All components zero.
    pub const ZERO: Self = Self {
        x: 0.,
        y: 0.,
        z: 0.,
        w: 0.,
        oklab: false,
    };
    pub(crate) fn to_k(self) -> k::MotionValue {
        let Self { x, y, z, w, oklab } = self;
        k::MotionValue { x, y, z, w, oklab }
    }
    /// One component.
    pub fn scalar(x: f64) -> Self {
        k::motion_value_scalar(x).unwrap().into()
    }
    /// Two components.
    pub fn new(x: f64, y: f64) -> Self {
        k::motion_value_new(x, y).unwrap().into()
    }
    /// Four components.
    pub fn four(x: f64, y: f64, z: f64, w: f64) -> Self {
        k::motion_value_four(x, y, z, w).unwrap().into()
    }
    /// A tagged variation axis.
    pub fn axis(tag: u32, value: f64) -> Self {
        k::motion_value_axis(tag, value).unwrap().into()
    }
    /// Read the variation tag.
    pub fn axis_tag(self) -> u32 {
        k::motion_value_axis_tag(&self.to_k()).unwrap()
    }
    /// Premultiply an Oklab value.
    pub fn oklab(l: f64, a: f64, b: f64, alpha: f64) -> Self {
        k::motion_value_oklab(l, a, b, alpha).unwrap().into()
    }
    /// Convert to Oklab.
    pub fn to_oklab(self) -> Self {
        k::motion_value_to_oklab(&self.to_k()).unwrap().into()
    }
    /// Compare in a common space.
    pub fn same(self, b: Self) -> bool {
        k::motion_value_same(&self.to_k(), &b.to_k()).unwrap()
    }
    /// Linear sRGB and alpha.
    pub fn linear_srgb(self) -> ([f64; 3], f64) {
        let [x, y, z, w] = four(k::motion_value_linear_srgb(&self.to_k()).unwrap());
        ([x, y, z], w)
    }
    /// Premultiply floating-point channels.
    pub fn rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        k::motion_value_rgba(r, g, b, a).unwrap().into()
    }
    /// Premultiply byte channels.
    pub fn rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        k::motion_value_rgba8(r, g, b, a).unwrap().into()
    }
    /// Return channels as bytes.
    pub fn to_rgba8(self) -> [u8; 4] {
        k::motion_value_to_rgba8(&self.to_k())
            .unwrap()
            .to_be_bytes()
    }
    /// Straight channels.
    pub fn straight(self) -> [f64; 4] {
        four(k::motion_value_straight(&self.to_k()).unwrap())
    }
    /// All components finite.
    pub fn is_finite(self) -> bool {
        k::motion_value_is_finite(&self.to_k()).unwrap()
    }
    /// Interpolate at the specified progress.
    pub fn lerp(self, b: Self, t: f64) -> Self {
        k::motion_value_lerp(&self.to_k(), &b.to_k(), t)
            .unwrap()
            .into()
    }
    /// Representable by the property.
    pub fn fits(self, p: Property) -> bool {
        k::motion_value_fits(&self.to_k(), p as u32).unwrap()
    }
    /// Apply a callback to each component.
    pub fn map(self, f: impl Fn(f64) -> f64) -> Self {
        let mut req = [0.; 8];
        let n = k::motion_value_map(&self.to_k(), &mut req).unwrap();
        self.invoke(self, &req, n, |x, _| f(x))
    }
    /// Apply a callback to pairs in a common space.
    pub fn zip(self, b: Self, f: impl Fn(f64, f64) -> f64) -> Self {
        let mut req = [0.; 8];
        let n = k::motion_value_zip(&self.to_k(), &b.to_k(), &mut req).unwrap();
        self.invoke(b, &req, n, f)
    }
    fn invoke(self, b: Self, req: &[f64; 8], n: u32, f: impl Fn(f64, f64) -> f64) -> Self {
        assert_eq!(n, 4);
        let mut answers = [0.; 4];
        for (reply, pair) in answers.iter_mut().zip(req.chunks_exact(2)) {
            *reply = f(pair[0], pair[1]);
        }
        let [x, y, z, w] = answers;
        k::motion_value_finish(&self.to_k(), &b.to_k(), &k::MotionFour { x, y, z, w })
            .unwrap()
            .into()
    }
    /// Return the four stored components.
    pub fn components(self) -> [f64; 4] {
        four(k::motion_value_components(&self.to_k()).unwrap())
    }
}
impl core::ops::Add for Value {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        k::motion_value_add(&self.to_k(), &b.to_k()).unwrap().into()
    }
}
impl core::ops::Sub for Value {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        k::motion_value_sub(&self.to_k(), &b.to_k()).unwrap().into()
    }
}
