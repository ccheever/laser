include!("inputs.rs");
include!("context.rs");
use contract_lower::ComponentTier;

fn main() {
    context();
    boundary();
    // The test enumerates every public tier in declaration order.
    let tiers = include!("tiers.rs");
    println!("default\t{}", ComponentTier::default() as u32);
    for tier in tiers {
        println!("tier\t{}\t{}\t{}", tier as u32, tier.compiles_defs(), tier.compiles_frames());
    }
}
