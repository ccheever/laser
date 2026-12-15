"""Harvest the max-width fixture without adding an export to exact-delivery."""
def extract_boot(rust,work):
    src=rust/"delivery/src"
    def source(name):
        return (src/(name+".rs")).read_text()
    lib=source("lib")
    record=source("record")
    boot=source("boot")
    case=source("boot_tests").replace("#[test]","").replace("fn the_boot_record_fits_with_two_releases_and_maximum_width_values()","pub fn run_max()")
    case=case.replace('println!("max-width boot record uses {} bytes", bytes.len());','crate::boot_bytes::vector(&bytes);')
    # The fields and serialization derives are copied verbatim. Isolate
    # these private definitions from the public exact_delivery symbols.
    digest=lib[lib.index("mod digest_hex {"):].split("\n}",1)[0]+"\n}"
    declarations=record[record.index("pub(crate) const BOOT_BYTES"):record.index("// A JSON byte array")]
    declarations+=record[record.index("#[derive"):record.index("impl BootRecord")]
    declarations+=record[record.index("mod compact_schema"):].split("\n}",1)[0]+"\n}"
    bid=boot[boot.index("#[derive(Clone, Copy, Debug, Deserialize"):].split("\n",2)[:2]
    attempts=boot[boot.index("#[derive(Clone, Deserialize"):boot.index("/// A pre-opened")]
    body="""use exact_delivery::{BlobDigest,ReleaseId,Schema};
use serde::{Deserialize,Serialize};
"""+digest+"\nmod record {use super::*;\n"+declarations+"\n}\nmod boot {use super::*; use record::BootRecord;\n"+"\n".join(bid)+"\n"+attempts+"\nmod fixture {"+case+"}\npub use fixture::run_max;\n}\nuse boot::BootId;\n"
    (work/"max_boot.rs").write_text(body)
