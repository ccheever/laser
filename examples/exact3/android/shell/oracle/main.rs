mod handlers;
mod contacts;
mod moves;
mod windows;
use exact_android_shell::{Input, KeySample, PadAxisSample, PadButtonSample, Phase};
mod clock;
mod events;
mod input;
mod lifecycle;
mod post;
mod view;
fn main() {
    clock::emit();
    view::emit();
    post::emit();
    input::emit();
    lifecycle::emit();
    events::emit();
    registration();
    windows::emit();
    handlers::emit();
    moves::emit();
    contacts::emit();
}

extern crate self as jni;
pub mod sys {
    pub const JNI_VERSION_1_6: i32 = 0x10006;
    pub const JNI_ERR: i32 = -1;
}
pub mod errors {
    pub type Result<T> = std::result::Result<T, ()>;
}
struct Vm(std::cell::Cell<u32>, u32);
impl Vm {
    fn op(&self, op: u32) -> errors::Result<()> {
        assert_eq!(self.0.get() + 1, op);
        self.0.set(op);
        if self.1 == op {
            Err(())
        } else {
            Ok(())
        }
    }
    fn attach_current_thread_for_scope(
        &self,
        f: impl FnOnce(&Self) -> errors::Result<()>,
    ) -> errors::Result<()> {
        self.op(1)?;
        f(self)
    }
    fn find_class(&self, _: ()) -> errors::Result<()> {
        self.op(2)
    }
    fn register_native_methods(&self, _: &(), _: ()) -> errors::Result<()> {
        self.op(3)
    }
}
fn registration() {
    println!("pub fn test_ash_registration() -> bool:");
    for fail in 0..=3 {
        let vm = Vm(0.into(), fail);
        let result = exact_android_shell::register_surface_activity!(vm, (), ());
        for i in 0..vm.0.get() {
            println!("\tif ash_register({i}, true)!={}: return false", i + 1);
        }
        println!(
            "\tif ash_register({}, {})!={result}: return false",
            vm.0.get() - u32::from(fail != 0),
            fail == 0
        );
    }
    println!("\treturn ash_register(4,true)==-1");
    let class = include_str!(concat!(env!("ASH_ABI"), "/class.txt"));
    let routes = include_str!(concat!(env!("ASH_ABI"), "/routes.txt"));
    println!("pub fn test_ash_routes() -> bool:\n\tfacets fuel\n\tlet names=b\"{class}\"\n\tlet routes=b\"{routes}\"\n\tfor i in 0..<names.len:\n\t\tif ash_route_byte(true,i)!=as_u32(names[i]): return false\n\tfor i in 0..<routes.len:\n\t\tif ash_route_byte(false,i)!=as_u32(routes[i]): return false\n\treturn ash_route_byte(true,names.len)==256 and ash_route_byte(false,routes.len)==256");
}
