#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadSlice { pub ptr: *const u32, pub len: u32 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteSlice { pub ptr: *mut u32, pub len: u32 }
unsafe extern "C" {
    fn natural_clear(h:WriteSlice,out:*mut u32)->u32;
    fn natural_push(s:ReadSlice,h:WriteSlice,c:u32,l:u32,out:*mut u32)->u32;
    fn natural_peek(h:ReadSlice,c:u32,a:u32,out:*mut u64)->u32;
    fn tuned_clear(h:WriteSlice,out:*mut u32)->u32;
    fn tuned_push(s:ReadSlice,h:WriteSlice,c:u32,l:u32,out:*mut u32)->u32;
    fn tuned_peek(h:ReadSlice,c:u32,a:u32,out:*mut u64)->u32;
}
#[repr(C, align(16))]
struct Buffer([u32; 65536]);
type Clear = unsafe extern "C" fn(WriteSlice, *mut u32)->u32;
type Push = unsafe extern "C" fn(ReadSlice,WriteSlice,u32,u32,*mut u32)->u32;
type Peek = unsafe extern "C" fn(ReadSlice,u32,u32,*mut u64)->u32;
fn run(clear:Clear,push:Push,peek:Peek) {
    let mut h=Box::new(Buffer([0xdeadbeef;65536]));
    let mut input=Box::new(Buffer([0;65536]));
    let mut expected=Box::new(Buffer([0;65536]));
    let mut state=123456789u32;
    for x in &mut input.0 { state^=state<<13;state^=state>>17;state^=state<<5;*x=state; }
    input.0[..8].copy_from_slice(&[0,1,u32::MAX,0x80000000,0x7fffffff,16777216,0xff000000,16777217]);
    let original=input.0;
    unsafe {
        for c in [32,64,96,512,4096,65536] {
            let w=WriteSlice{ptr:h.0.as_mut_ptr(),len:c};
            let r=ReadSlice{ptr:h.0.as_ptr(),len:c};
            let mut out=777;
            assert_eq!(clear(w,&mut out),0); assert_eq!(out,0);
            expected.0.fill(0);
            for &n in &[32,c.min(96)/32*32,c.min(480)/32*32,c.min(16384)/32*32,c] {
                for cursor in [0,c-32,(c/64)*32] {
                    for limit in [0,1,17,16777216] {
                        let samples=ReadSlice{ptr:input.0.as_ptr(),len:n};
                        assert_eq!(push(samples,w,cursor,limit,&mut out),0);
                        let next=(cursor+n)%c;
                        assert_eq!(out,next);
                        for i in 0..n {expected.0[((cursor+i)%c) as usize]=(input.0[i as usize] as i32).max(-(limit as i32)).min(limit as i32) as u32;}
                        assert_eq!(&h.0[..c as usize],&expected.0[..c as usize]);
                        for age in 0..c {
                            let mut got=777;
                            assert_eq!(peek(r,next,age,&mut got),0);
                            assert_eq!(got,expected.0[((next+c-age-1)%c) as usize] as u64);
                        }
                    }
                }
            }
            for (n,cursor,limit) in [(0,0,0),(31,0,0),(c+32,0,0),(32,c,0),(32,1,0),(32,0,16777217)] {
                let snapshot=h.0;
                assert_eq!(push(ReadSlice{ptr:input.0.as_ptr(),len:n},w,cursor,limit,&mut out),0);
                assert_eq!(out,u32::MAX);assert_eq!(h.0,snapshot);
            }
            for (cursor,age) in [(c,0),(1,0),(0,c)] {
                let mut got=0;assert_eq!(peek(r,cursor,age,&mut got),0);assert_eq!(got,u64::MAX);
            }
        }
        for c in [0,1,31,33,65537,u32::MAX] {
            let snapshot=h.0;
            let w=WriteSlice{ptr:h.0.as_mut_ptr(),len:c};
            let r=ReadSlice{ptr:h.0.as_ptr(),len:c};
            let mut out=0;let mut got=0;
            assert_eq!(clear(w,&mut out),0);assert_eq!(out,u32::MAX);
            assert_eq!(push(ReadSlice{ptr:input.0.as_ptr(),len:32},w,0,1,&mut out),0);assert_eq!(out,u32::MAX);
            assert_eq!(peek(r,0,0,&mut got),0);assert_eq!(got,u64::MAX);
            assert_eq!(h.0,snapshot);
        }
    }
    assert_eq!(input.0,original);
}
fn main(){run(natural_clear,natural_push,natural_peek);run(tuned_clear,tuned_push,tuned_peek);println!("both controls passed full-state, every-age, limiter-extreme and invalid-input checks");}
