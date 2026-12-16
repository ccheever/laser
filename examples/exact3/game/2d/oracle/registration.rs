// Keep the renderer callback type and observe which registration was made.
struct RegistrationLog(u32);
impl RegistrationLog {
    fn poses(&mut self) { self.0 = 1; }
    fn pose_order(&mut self, _: fn(u64, &exact_game_core::math::Pose) -> u64) { self.0 = 2; }
    fn pose_order_y(&mut self, _: fn(u64, &exact_game_core::math::Pose) -> u64) { self.0 = 0; }
    fn sampler(&mut self, binding:u32, filter:Filter) {
        assert_eq!(binding,2);
        if filter==Filter::Linear {self.0 |= 4;}
    }
}

struct RegistrationInput(u32);
impl RegistrationInput {
    fn fault(&self, f:Fault2d) -> bool {self.0 & (1 << (f as u32)) != 0}
    fn register(&self, r:&mut RegistrationLog) -> Vec<u8> {
        // POSE_BRANCH
        // SAMPLER_BRANCH
        // QUAD_BYTES
        quad
    }
}
