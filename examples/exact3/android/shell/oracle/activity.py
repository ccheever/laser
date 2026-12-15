"""Extract portable branches of Android-only JNI entry points from the pin."""
import re

def capture(src, work, run, args):
    world=(src/'android/world_surface.rs').read_text()
    def body(name, start, stop):
        part=world.split('fn '+name,1)[1]
        return part[part.index(start):part.index(stop)]
    post=body('world_post_message','if handle == 0','let activity =')
    event=body('world_key','if handle == 0','let activity =')
    assert body('world_generic_motion','if handle == 0','let activity =')==event
    limit=body('world_take_haptics','let cap = kinds','if cap == 0')
    registration=(src/'android.rs').read_text().split('let world_ok =',1)[1]
    registration=registration[registration.index('if activity_ok'):].split('\n}')[0]
    # Supply just the two JNI ABI constants and method results. Cargo's
    # unmodified JVM tests also check the actual registration code.
    (work/'abi/host.rs').write_text('''
type jint = i32;
struct Loan(usize);
impl Loan {
    fn is_null(&self) -> bool { self.0 == 0 }
    fn len(&self, _: ()) -> Result<usize, ()> { Ok(self.0) }
}
fn post(handle:i64, text:Loan) -> Result<jint,()> {'''+post+'''Ok(0) }
fn event(handle:i64, event:Loan) -> Result<bool,()> {'''+event+'''Ok(true) }
fn limit(kinds:Loan,intensities:Loan,sharpnesses:Loan) -> Result<usize,()> {
    let env=();'''+limit+'''Ok(cap) }
fn register(activity_ok:bool,world_ok:bool)->i32 {
'''+registration.replace('::jni::sys::JNI_VERSION_1_6','65542').replace('::jni::sys::JNI_ERR','-1')+'\n}\n')
    reports=(src/'android/view_reports.rs').read_text()
    reasons=re.findall(r'jni_str!\(\s*"(Supply [^"]+)"',reports)
    assert len(reasons)==4
    (work/'abi/reasons.txt').write_text('\n'.join(reasons))
    run(*args,'oracle/activity.rs','-o',work/'activity')
    return run(work/'activity')
