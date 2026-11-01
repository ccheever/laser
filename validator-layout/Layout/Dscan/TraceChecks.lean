import Layout.Dscan.Relation
import SDscan.Split.ExampleStage4

/-! [observed] Finite probes of the canonical classifier and byte guards on
the existing admitted 160-instruction dscan empty-input run. No universal
typing, access slice or changed-image execution is asserted.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — test actual reachable prefixes before freezing the policy interface.
-/
namespace Layout.Dscan.TraceChecks
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

instance exitDecision (env : AddressUse.Env) : Decidable (ExitEnv env) := by
  unfold ExitEnv
  infer_instance

def typingCheck : List Instr → AddressUse.Env → Bool
  | [],env => decide (ExitEnv env)
  | i::rest,env => siteCheck env i && typingCheck rest (siteAfter env i)

instance containsDecision (r : Region) (address : Addr) : Decidable (r.Contains address) := by
  unfold Region.Contains
  infer_instance

def keptCheck (a : EntryInput) (address : Addr) : Bool :=
  (SPromote.ShiftedRegions.fixedRegions lexerS3 a).any (fun r => decide (r.Contains address)) &&
  SPromote.Context.links.all (fun offset => ! (List.range 8).any
    (fun byte => address == a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte))

theorem keptCheck_sound (a : EntryInput) (address : Addr) (checked : keptCheck a address = true) :
    KeptByte a address := by
  obtain ⟨fixed,free⟩ := Bool.and_eq_true_iff.mp checked
  obtain ⟨region,member,contains⟩ := List.any_eq_true.mp fixed
  refine ⟨⟨region,member,of_decide_eq_true contains⟩,?_⟩
  intro offset present overlap
  obtain ⟨byte,small,equal⟩ := overlap
  have absent := List.all_eq_true.mp free offset present
  have hit : (List.range 8).any (fun byte =>
      address == a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) = true :=
    List.any_eq_true.mpr ⟨byte,List.mem_range.mpr small,beq_iff_eq.mpr equal⟩
  rw [hit] at absent
  contradiction

def inPoolCheck (a : EntryInput) (event : Lower.Access) : Bool :=
  let pool := (a.imageBase+24108).toNat
  decide (pool ≤ event.addr.toNat ∧ event.addr.toNat+event.bytes ≤ pool+309)

/-- Tests the old-side byte demands. New-pool separation is a pairing/entry
obligation and is deliberately not inferred by this old-run probe. -/
def accessCheck (a : EntryInput) (env : AddressUse.Env) (i : Instr) (s : MState) : Bool :=
  match site env i with
  | .normal .save | .normal .restore =>
    match i with
    | .memory load .x 30 6 (.offset off) =>
      s.machine.x 6 == a.frames && SPromote.Context.links.contains off.toNat &&
      (!load || (List.range 8).all (fun j => s.initialized (s.machine.x 6+off+BitVec.ofNat 64 j)))
    | _ => false
  | .normal .poolLoad | .normal .literal | .indexed .poolLoad =>
    (Lower.accesses i s.machine).all (inPoolCheck a)
  | _ => (Lower.accesses i s.machine).all (fun event =>
      (List.range event.bytes).all (fun byte => keptCheck a (event.addr+BitVec.ofNat 64 byte)))

def accessTrace (a : EntryInput) : List Instr → AddressUse.Env → MState → Bool
  | [],_,_ => true
  | i::rest,env,s => accessCheck a env i s && accessTrace a rest (siteAfter env i) (Word.exec i s)

theorem actual_empty_typing : typingCheck SDscan.Split.ExampleData.instructions entryEnv = true := by
  decide +kernel

theorem actual_empty_accesses : accessTrace SDscan.Split.Vacuity.input
    SDscan.Split.ExampleData.instructions entryEnv (SDscan.Split.Vacuity.target 4) = true := by
  decide +kernel

#print axioms keptCheck_sound
#print axioms actual_empty_typing
#print axioms actual_empty_accesses
#print axioms SDscan.Split.ExampleStage4.completion
end Layout.Dscan.TraceChecks
