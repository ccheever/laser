fn main(){
    // Also reach the linked library at an early refusal boundary that
    // cannot launch, reserve or modify a simulator.
    let err=exact_session_ios::Ios::launch_at(std::path::Path::new("app"),std::path::Path::new("/")).err().unwrap();
    assert_eq!(err,"the iOS copy needs a session directory");
    pool::capture();
    design::capture();
}
