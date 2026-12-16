let cpu=super::format::crc32_instructions();
#[cfg(any(test, feature="observe"))]
let old=CRC32_BYTES.get();
#[cfg(not(any(test, feature="observe")))]
let old=0;
let (sum, total)=super::format::stream(parts,true,cpu.as_ref(),old);
#[cfg(any(test, feature="observe"))]
CRC32_BYTES.set(super::format::publish_meter(old,total));
sum
