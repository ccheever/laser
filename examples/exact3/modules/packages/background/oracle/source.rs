// The platform source test never calls the package. Observe its exact str
// operands in a separate example and keep all its original assertions.
trait Observe {
    fn observed_find(&self, needle: &str) -> Option<usize>;
    fn observed_contains(&self, needle: &str) -> bool {
        self.observed_find(needle).is_some()
    }
}
impl Observe for str {
    fn observed_find(&self, needle: &str) -> Option<usize> {
        let index = self.find(needle);
        println!("{}", serde_json::json!([self, needle, index]));
        index
    }
}
fn main() {
    seeded_default_cold_wake_and_cross_session_cancel_are_refused();
}
