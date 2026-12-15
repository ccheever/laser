#[repr(C)]
struct Input<T>(*const T, u32);
#[repr(C)]
struct Loan<T>(*mut T, u32);
fn input<T>(s: &[T]) -> Input<T> {
    Input(s.as_ptr(), s.len().try_into().unwrap())
}
fn loan<T>(s: &mut [T]) -> Loan<T> {
    Loan(s.as_mut_ptr(), s.len().try_into().unwrap())
}
