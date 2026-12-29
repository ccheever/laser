#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Cut = 1,
    TooLarge,
    Full,
    BadOffset,
    NoParent,
}
