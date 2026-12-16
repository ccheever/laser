"""Compile the private helper and independent parts of the fixture verbatim."""
import os
from pathlib import Path
import subprocess
s=Path(os.environ['EA_BUILD'])
tests=Path(os.environ['RUST_TREE'])/'engine/api/tests/completions'
borrow=(tests/'borrowing.rs').read_text()
fingerprint=borrow[borrow.index('fn wanted_hex('):borrow.index('fn find_unit(')]
image=(tests/'image_scene.rs').read_text()
flight=Path('oracle/flight.rs').read_text().replace('// STOCK',image[image.index('    fn check_flight('):image.index('    pub fn image_sizes(')])
private=(tests/'private_fields.rs').read_text()
effects=private[private.index('!turn.writes.is_empty()'):private.index('\n            });',private.index('!turn.writes.is_empty()'))]
host=(tests/'harness.rs').read_text()
def block(start,end):
    return host[host.index(start):host.index(end,host.index(start))]
(s/'fixture_sources.rs').write_text("fn effects(turn:&Effect)->bool{"+effects+"}\n"+fingerprint+flight+'''#[allow(dead_code)]
mod private {
'''+private+'''
pub fn refusal(field:Field)->Verdict {field.refusal()}
}
mod fixture {
use exact_engine_api::*;
use exact_scene::Snapshot;
use exact_scene::text::{AxisOffer, Measurement, StyledPlatform};
'''+block('pub struct Fixed;', 'pub fn host()')+block('pub fn response(', 'pub struct Drive')+
host[host.index('pub fn unchanged('):]+'}\n')
subprocess.run(['python3','oracle/link.py','vectors.artifacts','fixtures','fixtures','exact_engine_api','exact_scene','serde_json'],check=True)
(s/'fixtures.lsrk').write_bytes(subprocess.check_output([s/'fixtures']))
