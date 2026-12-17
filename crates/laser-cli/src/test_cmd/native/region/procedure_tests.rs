//! @ref LLP 0047.010.004#revision — change numeric evidence only.
//! Never run a changed word.
use super::*;

const K: &str = include_str!("../../../../../../examples/direct/placement/shared.lsrk");
const PAIR: &str = include_str!("../../../../../../examples/direct/placement/shared.lsrm");

fn module() -> laser_ir::IrModule {
    let beam = laser_syntax::compact::lower_selection(K).unwrap().0;
    laser_ir::elaborate_k("private", &beam, &[], None).0
}

#[test]
fn private_call_reads_back_the_linked_second_site_before_input() {
    let m = module();
    let g = Region::parse(&m, PAIR).unwrap();
    let unit = laser_emit_c::emit::emit_field_caller(&m, "checkPair", g.name(), None).unwrap();
    let (_, mut leaf) = g.direct_caller("checkPair", LIMIT).unwrap();
    let original = leaf.assembly.clone();
    for (from, to, why) in [
        ("", "", "empty trial"),
        ("Lpc10:\nbl Lpc16", "Lpc10:\nbl Lpc17", "linked listing"),
        (
            "Lpc11:\nmov x30, x17",
            "Lpc11:\nmov x30, x16",
            "linked listing",
        ),
        ("Lpc18:\nret", "Lpc18:\nret x17", "linked listing"),
    ] {
        assert!(original.contains(from));
        leaf.assembly = original.replacen(from, to, 1);
        // The unchanged positive link reaches the zero case count.
        // All three changed links must fail even earlier.
        let dir = Scratch::new().unwrap();
        let empty = dir.0.join("empty");
        fs::write(&empty, 0u64.to_le_bytes()).unwrap();
        let err = execute(&dir, &leaf, &empty, 0, 0, Some(&unit))
            .unwrap_err()
            .to_string();
        assert!(err.contains(why), "{from:?}: {err}");
    }
}

// XOR of the two outputs can mask matching changes in the top bit.
// Observe each output separately on both sides of the carry boundary.
#[test]
#[ignore = "requires pinned Lean and Apple Arm64"]
fn private_call_returned_halves() {
    let single = K
        .replace("(low+%c)^high", "low+%c")
        .replace("(high+%d)^low", "high+%d");
    let body = PAIR
        .replace("    eor x6, x6, x.high\n", "")
        .replace("    eor x6, x6, x.low\n", "");
    assert_ne!(single, K);
    assert_ne!(body, PAIR);
    let dir = Scratch::new().unwrap();
    let file = dir.0.join("pair.lsrk");
    let listing = dir.0.join("halves.lsrm");
    let data = dir.0.join("halves.cases");
    fs::write(&file, single).unwrap();
    fs::write(&listing, body).unwrap();
    let mut cases = String::new();
    for a in [0u64, 1, (1 << 63) - 1, 1 << 63, u64::MAX] {
        for b in [0, 2, 1 << 63, u64::MAX] {
            cases += &format!("{a} {b} 0 0 0 => {}\n{a} {b} 0 0 1 => {a}\n", a ^ b);
        }
    }
    fs::write(&data, cases).unwrap();
    trial(
        file.to_str().unwrap(),
        listing.to_str().unwrap(),
        data.to_str().unwrap(),
        Some(LIMIT),
        Some("checkPair"),
        true,
    )
    .unwrap();
}

#[test]
#[ignore = "requires pinned Lean"]
fn private_call_rejects_a_different_valid_return_site() {
    let m = module();
    let g = Region::parse(&m, PAIR).unwrap();
    let (mut proof, leaf) = g.direct_caller("checkPair", LIMIT).unwrap();
    assert_eq!(g.call_image(), Some(leaf.words.as_slice()));
    assert_eq!(leaf.words.len(), 19);
    assert!(proof.contains("∧ Private.AllReturn layout linkedImage"));
    proof.push_str(r#"
namespace Laser.RegionCredits
set_option maxRecDepth 12000
set_option maxHeartbeats 6000000

def accepts (l : Private.Layout) (body : Words) :=
  Private.valid l allocation image body graph
example : accepts layout linkedImage := mappedCalls

-- Stale displacement, jump into a restore, save in the wrong cell,
-- wrong BL, jump without linking, altered return and wrong restore.
example : [(0,0xb5000144),(0,0xb5000164),(1,0xaa1e03f0),
           (2,0x94000006),(10,0x14000006),(18,0xd65f0220),
           (11,0xaa1003fe),(16,0xca000000)].all
  (fun ⟨i,w⟩ => !accepts layout (linkedImage.set i w)) := by decide +kernel
example : !accepts {layout with pc := layout.pc.set 6 11} linkedImage := by decide +kernel
example : !accepts {layout with pc := layout.pc.set 17 3} linkedImage := by decide +kernel
example : !accepts {layout with live := layout.live.set 18 0} linkedImage := by decide +kernel
example : !accepts {layout with calls := [⟨1,0,[64,129]⟩,⟨12,0,[129,64]⟩]} linkedImage := by decide +kernel

-- The declarations cannot create effects or make a read disappear.
def procClaims (r : Private.Routine) := accepts {layout with routines := [r]} linkedImage
def pair : Private.Routine := ⟨16,2,3,3,[64,129],[64,129],[0,1,3]⟩
example : procClaims pair := by decide +kernel
-- Downgrade the second edit to take. Keep the actual use/write
-- masks, ordered requests and both live sets intact.
def takeHigh := {pair with results := [64]}
def takeLayout := {layout with routines := [takeHigh], calls := [⟨1,0,[64]⟩,⟨12,0,[64]⟩]}
example : Private.summary allocation linkedImage takeHigh := by decide +kernel
example : !Private.instanceOK takeLayout allocation image linkedImage ⟨1,0,[64]⟩ := by decide +kernel
example : !accepts takeLayout linkedImage := by decide +kernel
example : !procClaims {pair with inputs := 1} := by decide +kernel
example : !procClaims {pair with writes := 1} := by decide +kernel
example : !procClaims {pair with writes := 7, tags := [64,129,2]} := by decide +kernel
example : !procClaims {pair with defined := [0,3,3]} := by decide +kernel
example : !procClaims {pair with defined := [0,1,1]} := by decide +kernel
-- A redundant mov and use of x9. Omitting the definite mov from
-- the facts before the XOR would misclassify scratch as input.
def extraWords : Words := [0xca010000,0xca010001,0xd2800029,0xca000129,0xd65f03c0]
def scratch : Private.Routine := ⟨0,4,3,515,[64,129,9],[64,129],[0,1,3,515,515]⟩
def forgotten := {scratch with inputs := 515, defined := [0,1,3,3,515]}
example : Private.summary allocation extraWords scratch := by decide +kernel
example : Private.inferred extraWords forgotten = (515,515) := by decide +kernel
example : !Private.summary allocation extraWords forgotten := by decide +kernel
-- A forward jump skips a word. Even a fabricated full register
-- bank on the unreachable predecessor must fail admission.
def skipped : Words := [0x14000002,0xca000129,0xca010000,0xca010001,0xd65f03c0]
def unreachableWord : Private.Routine := ⟨0,4,3,515,[64,129,9],[64,129],[0,515,0,1,3]⟩
example : !Private.summary allocation skipped unreachableWord := by decide +kernel
example : !Private.registerOnly 0xf9400041 := by decide +kernel
example : Private.useDef 0x54000000 0 = some (2^49,0) := by decide +kernel
example : Private.useDef 0x54000002 0 = some (2^50,0) := by decide +kernel
example : Private.useDef 0x6b01001f 0 = some (3,Private.flags) := by decide +kernel
end Laser.RegionCredits
"#);
    replay_certificate(&Scratch::new().unwrap(), &proof).unwrap();
}
