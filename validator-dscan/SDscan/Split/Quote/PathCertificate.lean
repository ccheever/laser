import SDscan.Split.Quote.HitFetch
import SDscan.Split.Quote.Reserved

/-! [inferred] All machine clauses in a local path refer to the same final
state. Callee-saved x22 is deliberately not asserted constant by a quote
macro: the original scalar quote path writes it too.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — couple the actual run and its safety monitors.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure PathCertificate (a : EntryInput) (code : List Arm64.Instr) (initial : FragmentV1Machine.State) where
  final : FragmentV1Machine.State
  executed : final = Word.execute code initial
  ran : FragmentV1Machine.run code.length initial = some final
  decoded : Word.Decodes code initial
  safe : Word.Safe code initial
  inCode : Word.InCode (after 2).toArtifact code initial
  dataSafe : DataSafe a code.length initial
  stack : SPConstant code.length initial
  reserved : ReservedConstant code.length initial
  immutable : Immutable initial final
  memory : final.machine.mem = initial.machine.mem
  initialized : final.initialized = initial.initialized

theorem path_certificate (a : EntryInput) (code : List Arm64.Instr) (initial : FragmentV1Machine.State)
    (input : initial.entry.input = a)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) initial)
    (decoded : Word.Decodes code initial) (safe : Word.Safe code initial)
    (inCode : Word.InCode (after 2).toArtifact code initial)
    (reserved : ∀ instruction ∈ code, ReservedInstruction instruction)
    (readOnly : code.all Quote.readOnly = true) : Nonempty (PathCertificate a code initial) := by
  have kept := readOnly_execute code (List.all_eq_true.mp readOnly) initial
  exact ⟨⟨Word.execute code initial,rfl,Word.run_of_decodes code initial decoded,decoded,safe,inCode,
    Word.dataSafe code initial input decoded safe,Word.spConstant code initial decoded reserved,
    Word.reservedConstant code initial decoded reserved,
    Word.execute_immutable code initial runtime.compatible safe,kept.1,kept.2⟩⟩

theorem vector_path_certificate (a : EntryInput) (indices : List Nat) (initial : FragmentV1Machine.State)
    (input : initial.entry.input = a)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) initial)
    (decoded : Word.Decodes (vectorPath indices) initial) (safe : Word.Safe (vectorPath indices) initial)
    (inCode : Word.InCode (after 2).toArtifact (vectorPath indices) initial)
    (bounds : ∀ i ∈ indices, 4392 ≤ i ∧ i < 4423)
    (readOnly : (vectorPath indices).all Quote.readOnly = true) :
    Nonempty (PathCertificate a (vectorPath indices) initial) := by
  apply path_certificate a _ initial input runtime decoded safe inCode _ readOnly
  intro instruction member
  change instruction ∈ indices.map vector at member
  obtain ⟨i,indexMember,rfl⟩ := List.mem_map.mp member
  have bound := bounds i indexMember
  exact vector_reserved i bound.1 bound.2

#print axioms path_certificate
end SDscan.Split.Quote
