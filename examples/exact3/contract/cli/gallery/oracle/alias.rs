fn main() {
    let role=exact_kernel_style::generated::symbol_role("xmark").unwrap();
    let id=exact_kernel_style::generated::SYMBOL_ROLES.iter().position(|s|*s==role).unwrap();
    println!("xmark\t{id}");
}
