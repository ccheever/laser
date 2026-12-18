//! @ref LLP 0049.016.006#revision — exercise both implementations of
//! the register policy. Invalid programs reach Lean without the K parser.
use super::{Trial, build};

#[test]
fn vector_bank_decoder_observes_each_operand_class() {
    let t = Trial::new("bank-model");
    t.write(
        "lean-toolchain",
        include_str!("../../../../lean/LaserCheck/lean-toolchain"),
    );
    t.write(
        "Bank.lean",
        concat!(
            include_str!("../../../../lean/LaserCheck/LaserCheck/MachineResult.lean"),
            r#"
namespace Laser.Machine

-- Seed even reserved slots to exercise read-side checks independently.
def testFile : File := {v := fun _ => some (.full (.word 0) (.word 1))
                        base := fun i => if i == 0 then some (0,0,4) else none}

def permitted (x : Nat) : Bool := !(8 ≤ x && x ≤ 15) && x ≤ 31
def locations (v : Nat) := [16+2*v, 17+2*v]

def operands : Bool := (List.range 32).all fun d =>
  (List.range 32).all fun n =>
    let both := permitted d && permitted n
    let three := [0x4ea08400,0x4e208400,0x4e608400,0x4ee08400,0x6e201c00,0x4ea01c00,0x4e601c00]
    let unary := [0x6e30a800,0x4e205800,0x4e31b800,0x6e303800,0x6e703800,0x6eb03800,
                  0x6e202800,0x6e602800,0x6ea02800,0x6e206800,0x6e606800,0x6ea06800]
    let mov := [0x4e083c00,0x4e183c00,0x0e013c00,0x0e023c00]
    let singleFile : File := {v := fun _ => some (.single (.num 1))}
    let pair := d + 1024*n
    (step testFile (0x3dc00000+d)).isSome == permitted d &&
    (storeMask 0 (locations d) 0 (0x3d800000+d)).isSome == permitted d &&
    (step singleFile (0x0e043c00+32*n+d)).isSome == (d < 16 && permitted n) &&
    ((List.range 16).all fun i =>
      (step testFile (0x0e013c00+131072*i+32*n+d)).isSome == (d < 16 && permitted n)) &&
    (step testFile (0xad400000+pair)).isSome == (both && d != n) &&
    (step testFile (0xa9400000+pair)).isSome == (d < 16 && n < 16 && d != n) &&
    (storeMask 0 (locations d ++ locations n) 0 (0xad000000+pair)).isSome == both &&
    (unary.all fun op => (step testFile (op+32*n+d)).isSome == both) &&
    (mov.all fun op => (step testFile (op+32*n+d)).isSome == (d < 16 && permitted n)) &&
    (three.all fun op => (List.range 32).all fun m =>
      (step testFile (op+65536*m+32*n+d)).isSome == (both && permitted m))

#eval show IO Unit from do
  unless operands do throw (IO.userError "wrong register acceptance")

-- The extraction is dead, with the declared clobber matching its bits.
def dead (d : Nat) : Program :=
  ⟨[78,79], 2, [78,79], none, [(0,0),(0,0)], 1 <<< d, 0, false, false,
   false, [0x4e083c00+32*31+d], [], []⟩
#guard (machine (dead 15)).isSome
#guard (machine (dead 16)).isNone
#guard (machine (dead 31)).isNone
-- The independent REV has valid inputs. Both lanes of the tested
-- vector are initialized by the caller and returned unchanged.
def carry (r : Nat) : Program :=
  ⟨[1,r,r+1], 2, [r,r+1], none, [(0,0),(0,0),(0,0)], 1, 0, false, false,
   false, [0xdac00c20], [], []⟩
#guard (List.range 128).all fun i =>
  locationOK i == (i<32 || (48≤i && i<80)) &&
  (testFile.output (i+16)).isSome == permitted (i/2)
#guard (machine (carry 30)).isSome
#guard (machine (carry 32)).isNone
#guard (machine (carry 46)).isNone
#guard (machine (carry 48)).isSome
#guard (machine (carry 78)).isSome
#guard (machine (carry 80)).isNone
#guard (machine {dead 0 with registers := [78,77]}).isNone
def full31 : Program := {dead 0 with code := [0x4e205bff], xWrites := 0, vWrites := 2^31}
#guard (machine full31).isSome
#guard (machine {full31 with vWrites := 0}).isNone
-- A horizontal reduction defines only a partial scalar result.
#guard (machine {full31 with code := [0x6e303bff]}).isNone
-- Reduce into S31, preserving both lanes of V30 as the public result.
def extractS (d : Nat) : Program :=
  ⟨[76,77,78,79], 2, [76,77], none, [(0,0),(0,0),(0,0),(0,0)],
   1 <<< d, 2^31, false, false, false, [0x6e703bff,0x0e043fe0+d], [], []⟩
#guard (machine (extractS 15)).isSome
#guard (machine (extractS 16)).isNone
#guard (machine (extractS 31)).isNone
end Laser.Machine
"#
        ),
    );
    t.run("lean", &["-DwarningAsError=true", "Bank.lean"], true);
}

#[test]
fn vector_bank_uses_high_registers_for_ibex_stores() {
    let t = Trial::new("bank-stores");
    let source = include_str!("../../../../examples/ibex3/bytecode/stores.lsrk")
        .replace("q6", "q16")
        .replace("q7", "q31")
        .replace("v6.", "v16.")
        .replace("v7.", "v31.");
    t.write("entry.lsrk", &source);
    build(&t, "hot", &["--prove-asm"]);
    let listing = t.run("llvm-objdump", &["-d", "hot/lib.a"], true);
    assert!(
        listing
            .lines()
            .any(|l| l.contains("stp") && l.contains("q16, q31"))
    );
    assert!(
        listing
            .lines()
            .any(|l| l.contains("ldp") && l.contains("q16, q31"))
    );
    t.write(
        "store.c",
        r#"#include "entry.h"
#include <assert.h>
int main(void) {
    uint64_t data[16];
    for (unsigned i=0; i<16; ++i) data[i]=UINT64_C(0x9e3779b97f4a7c15)*(i+1);
    Transfer out;
    for(unsigned n=0; n<=4; ++n) {
        LaserSliceU64 a={data,4}, b={data+4,4}, c={data+8,4}, d={data+12,n};
        uint32_t status=laser_transfer(a,b,c,d,&out);
        if (n<4) { assert(status); continue; }
        assert(!status);
        uint64_t after[]={out.a0,out.a1,out.a2,out.a3}, live[]={out.l0,out.l1,out.l2,out.l3};
        for(unsigned i=0;i<4;++i) {
            assert(after[i]==((data[i]&~data[i+4])|data[i+8]));
            assert(live[i]==(after[i]|data[i+12]));
        }
    }
}"#,
    );
    t.run(
        "clang",
        &["-O2", "-Ihot", "store.c", "hot/lib.a", "-o", "stores"],
        true,
    );
    t.run("./stores", &[], true);
    for bad in ["8", "15", "32"] {
        t.write("entry.lsrk", &source.replace("q31", &format!("q{bad}")));
        assert!(build(&t, "fail", &["--prove-asm"]).contains("expected"));
    }
}
