//! Conversion between public path rows and the K parallel buffers.
use laser_motion as k;

// DECLARATIONS

/// The number of arguments of an absolute command.
pub fn arity(verb: u8) -> Option<usize> {
    let count = k::motion_path_arity(verb).unwrap();
    (count != u32::MAX).then_some(count as usize)
}

impl PathValue {
    fn verbs(&self) -> Vec<u8> {
        self.0.iter().map(|c| c.verb).collect()
    }
    fn args(&self) -> Vec<f64> {
        self.0.iter().flat_map(|c| c.args).collect()
    }
    /// Whether commands agree in order.
    pub fn interpolable(&self, other: &PathValue) -> bool {
        k::motion_path_value_interpolable(&self.verbs(), &other.verbs()).unwrap()
    }
    /// Interpolate compatible commands.
    pub fn lerp(&self, to: &PathValue, progress: f64) -> PathValue {
        let mut verbs = vec![0; self.0.len()];
        let mut args = vec![0.; 7 * self.0.len()];
        let p = k::motion_path_value_lerp(
            &self.verbs(),
            &to.verbs(),
            &self.args(),
            &to.args(),
            progress,
            &mut verbs,
            &mut args,
        )
        .unwrap();
        assert_eq!(p.status, 0);
        Self(
            verbs
                .into_iter()
                .zip(args.chunks_exact(7))
                .take(p.published as usize)
                .map(|(verb, row)| PathCommand {
                    verb,
                    args: row.try_into().unwrap(),
                })
                .collect(),
        )
    }
    /// Whether every argument is finite.
    pub fn is_finite(&self) -> bool {
        k::motion_path_value_is_finite(&self.args()).unwrap()
    }
    /// Write absolute path data.
    pub fn to_d(&self) -> String {
        let (verbs, args) = (self.verbs(), self.args());
        let n = k::motion_path_value_to_d(&verbs, &args, &mut []).unwrap();
        let mut text = vec![0; usize::try_from(n.needed).unwrap()];
        let w = k::motion_path_value_to_d(&verbs, &args, &mut text).unwrap();
        assert_eq!(w.status, 0);
        String::from_utf8(text).unwrap()
    }
}
