import Validator.Lower.FragmentV1.Certificate

/-!
[observed] Kernel regressions for the syntactic checker: one entry-shaped
fixture, then independent mutations of code, allocation and control metadata.
The fixture tests syntax only; encoding/placement remains a separate guarantee.
-- @ref LLP 0002.003#34-producers — syntactic correspondence cannot be inferred from valid encodings alone.
-/
namespace Validator.Lower.FragmentV1.Certificate.Tests
open Showcase.FragmentV1
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

def fn : Function := {
  name := "root", declarationId := "certificate-regression"
  locals := [⟨"n", .int .w64 .unsigned .size, "n"⟩,
    ⟨"cap", .int .w64 .unsigned .size, "cap"⟩]
  params := [.buffer ⟨"src", "u8", false⟩, .value "n", .buffer ⟨"tok", "Token", true⟩,
    .value "cap", .buffer ⟨"err", "Refusal", true⟩, .buffer ⟨"lev", "Level", true⟩,
    .buffer ⟨"saved", "Level", true⟩]
  results := List.replicate 3 (.int .w64 .unsigned .size)
  body := .ite .skip (.boolNot (.lit (.bool false)))
    (.ret [.lit (.bits .w64 0), .lit (.bits .w64 0), .local "n"])
    (.ret [.lit (.bits .w64 0), .lit (.bits .w64 0), .lit (.bits .w64 0)]) }

def program : Program := {
  provenance := ⟨"fragment-v1", "certificate-test", "test", "test", [], []⟩
  layouts := [sourceLayout, tokenLayout, refusalLayout, levelLayout]
  constants := [], functions := [fn]
  entry := ⟨"root", "src", "n", "tok", "cap", "err", "lev", "saved", "$frames", 720, 8, 16777214, 64, 10, 5793, 16⟩ }

def frame : FunctionFrame := ⟨"root", 80, 640,
  [⟨"n", .int .w64 .unsigned .size, 0, false, none⟩, ⟨"cap", .int .w64 .unsigned .size, 8, false, none⟩],
  [⟨"src",16,24⟩, ⟨"tok",32,40⟩, ⟨"err",48,56⟩, ⟨"lev",64,72⟩, ⟨"saved",80,88⟩],
  [96,104,112], (List.range 64).map (fun d => 120+8*d), 632⟩

def allocation : AllocationCandidate := ⟨[frame], (List.range 10).map (8*·)⟩

def spec : Resolved :=
  match expected program allocation [] with
  | .ok result => result
  | .error _ => ⟨[],[],[]⟩

def image : Image := {
  words := [], entryOffset := 0, codeBitmap := [], poolOffsets := []
  codeWords := spec.instructions.length, frameBytes := 720, allocation
  intentions := spec.instructions, nodes := spec.nodes, calls := spec.calls }

theorem accepts : check program allocation image = true := by decide +kernel

theorem rejects_missing_instruction :
    check program allocation {image with intentions := []} = false := by decide +kernel

theorem rejects_missing_nodes :
    check program allocation {image with nodes := []} = false := by decide +kernel

theorem rejects_spurious_call :
    check program allocation {image with calls := [⟨"root","ghost",[],0,.endFunction⟩]} = false := by
  decide +kernel

theorem rejects_entry_offset :
    check program allocation {image with entryOffset := 4} = false := by decide +kernel

theorem rejects_wrong_allocation :
    check program {allocation with hostSaveOffsets := []} image = false := by decide +kernel

#print axioms accepts
#print axioms rejects_missing_nodes
end Validator.Lower.FragmentV1.Certificate.Tests
