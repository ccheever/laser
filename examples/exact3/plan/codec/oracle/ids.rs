use exact_plan::{table_id, HEADER_COMPILER_IDENTITY, HEADER_EXT_FEATURES, MAX_TABLE_ROWS};

fn main() {
    println!("{} {MAX_TABLE_ROWS} {HEADER_EXT_FEATURES} {HEADER_COMPILER_IDENTITY}", table_id::COUNT);
    for mask in [
        table_id::BASE_MASK, table_id::COMPONENT_MASK, table_id::FRAMES_MASK,
        table_id::PAGINATED_MASK, table_id::CORE_MASK, table_id::OPTIONAL_MASK, table_id::ALL_MASK,
    ] {
        println!("{} {}", mask as u64, mask >> 64);
    }
    for id in 0..=u8::MAX {
        println!("{id} {} {}", table_id::name(id), table_id::table_digest(id));
    }
}
