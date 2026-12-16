// Oracle only. Restore the actual Option storage for the exchange control.
trait Publish {
    fn publish(&mut self, pending: Pending, serial: u64) -> Option<Pending>;
}
impl Publish for Option<Pending> {
    fn publish(&mut self, mut pending: Pending, serial: u64) -> Option<Pending> {
        pending.update.serial = serial;
        self.replace(pending)
    }
}
