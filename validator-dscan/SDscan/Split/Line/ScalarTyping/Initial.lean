import SDscan.Split.Line.ScalarTyping.TypeTrace
import SDscan.Split.Line.ScalarTyping.Stores

/-! [inferred] Instantiate the locally checked source descriptor monitor on
the independent scalar Run, rather than assuming any dscan transfer row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover real scalar descriptor homes at every actual prefix.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def environment (old : SShape.Run) : Environment := ⟨old.a,old.target.entry.machine.x 30⟩

theorem initial_homes (old : SShape.Run) : Homes (environment old) old.target := by
  intro cell member initialized
  have bounds := (metadata.2.1 cell member).1
  have inside : (privateFrameRegion lexerS3 old.a).Contains (old.a.frames+BitVec.ofNat 64 cell.1) := by
    change old.a.frames.toNat ≤ _ ∧ _ < old.a.frames.toNat+25904
    rw [SPromote.PrivateMemory.byte_toNat old.a.frames cell.1 25904 old.entry.frameNoWrap (by omega)]
    omega
  have uninitialized := SClean.Split.Memory.Source.entry_frame_uninitialized old.a old.memory old.contract _ inside
  change old.target.initialized (old.a.frames+BitVec.ofNat 64 cell.1) = true at initialized
  have ghosts : old.target.initialized = entryInitialized lexerS3 old.a := old.machine.2.1
  rw [ghosts,uninitialized] at initialized
  contradiction

theorem initial_registers (old : SShape.Run) : Registers (environment old) (row 0) old.target.machine := by
  intro q
  by_cases zero : regType (row 0) q.val = 0
  · rw [zero]; trivial
  · have pair := reg_member (row 0) q.val zero
    have allowed := metadata.2.2.2.2 _ pair
    rcases allowed with first | second | link
    · have name : q.val = 0 := congrArg Prod.fst first
      have tag : regType (row 0) q.val = 1 := congrArg Prod.snd first
      have same : q = 0 := Fin.ext name
      rw [tag,same]
      exact old.machine.2.2.1
    · have name : q.val = 1 := congrArg Prod.fst second
      have tag : regType (row 0) q.val = 2 := congrArg Prod.snd second
      have same : q = 1 := Fin.ext name
      rw [tag,same]
      exact old.machine.2.2.2.1
    · have name : q.val = 30 := congrArg Prod.fst link
      have tag : regType (row 0) q.val = 100 := congrArg Prod.snd link
      have same : q = 30 := Fin.ext name
      rw [tag,same]
      change old.target.machine.x 30 = old.target.entry.machine.x 30
      rw [old.entry.canonical]
      rfl

theorem initial (old : SShape.Run) : At (environment old) 0 old.target := by
  refine ⟨by decide,metadata.2.2.2.1,?_,old.entry.pc,old.machine.2.2.2.2.2.2.2.2,
    initial_registers old,initial_homes old⟩
  rw [old.entry.canonical]
  rfl

theorem typed_scalar (old : SShape.Run) : TypedPath (environment old) old.shaped old.target := by
  apply trace (environment old) old.shaped old.target 0 (initial old) old.entry.frameNoWrap
  · intro index bound equal
    exact SShape.Split.Control.host_not_index old index (by omega) equal.symm
  · exact (SShape.Split.Control.proof old).1
  · exact SShape.Split.Safety.proof old
  · exact WriteScope.shaped old

theorem TypedPath.homes {env code source} (typed : TypedPath env code source) : Homes env source := by
  cases code with
  | nil => exact typed
  | cons instruction rest => obtain ⟨index,reached,actual,later⟩ := typed; exact reached.homes

theorem prefix_homes (old : SShape.Run) (head rest : List Instr) (split : old.shaped = head++rest) :
    Homes (environment old) (Word.execute head old.target) :=
  (suffix (environment old) old.shaped head rest old.target (typed_scalar old) split).homes

#print axioms typed_scalar
#print axioms prefix_homes
end SDscan.Split.Line.ScalarTyping.Typing
