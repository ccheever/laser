import SDscan.Split.HelperIdent.SourceScope
import SDscan.Split.HelperIdent.TypeEntry
import SDscan.Split.HelperIdent.AtSummary

/-! [inferred] Shared actual-prefix facts: initialized source permission,
immutable padding and strict separation from all private frame bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use the 64 readable LF bytes only under the canonical entry contract.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def stateAt (run : Run 0) (head : List Arm64.Instr) : FragmentV1Machine.State :=
  Word.execute head (Reference.state 0 run.a run.target)

 theorem source_frame_ne (run : Run 0) (k offset : Nat) (kb : k < run.a.n+64) (ob : offset < 25904) :
    run.a.source+BitVec.ofNat 64 k ≠ run.a.frames+BitVec.ofNat 64 offset := by
  have sourceWrap := Contract.source_noWrap run.a run.memory run.contract
  have frameWrap := run.entry.frameNoWrap
  change run.a.frames.toNat+25904 ≤ 2^64 at frameWrap
  have separate := privateFrameRegion_disjoint run.contract (Contract.source_member run.a)
    (by change BufferRole.source ≠ .frames; decide)
  have sourceNumber := Lower.add_toNat run.a.source k (by change run.a.source.toNat+run.a.n+64 ≤ 2^64 at sourceWrap; omega)
  have frameNumber := Lower.add_toNat run.a.frames offset (by omega)
  intro equal
  have numbers := congrArg BitVec.toNat equal
  rw [sourceNumber,frameNumber] at numbers
  change run.a.frames.toNat+25904 ≤ run.a.source.toNat ∨ run.a.source.toNat+(run.a.n+64) ≤ run.a.frames.toNat at separate
  omega

 theorem prefix_available (run : Run 0) (head : List Arm64.Instr) : SourceAvailable run.a (stateAt run head) :=
  available_after run.a _ (reference_available run) head

 theorem prefix_input (run : Run 0) (head : List Arm64.Instr) (safe : Word.Safe head (Reference.state 0 run.a run.target))
    (k : Nat) (bound : k < run.a.n+64) :
    byteAt (stateAt run head).machine.mem run.a.source k =
      byteAt (Reference.state 0 run.a run.target).machine.mem run.a.source k := by
  have contract := Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry
  have entry := Reference.artifact 0 run.a run.target run.entry
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (before 0) run.a _ contract entry
  have immutable := Word.execute_immutable head (Reference.state 0 run.a run.target) runtime.compatible safe
  have member : Contract.sourceRegion run.a ∈ (Reference.state 0 run.a run.target).entry.regions := Contract.source_member run.a
  have inside : (Contract.sourceRegion run.a).Contains (run.a.source+BitVec.ofNat 64 k) :=
    Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap run.a run.memory run.contract) k bound
  exact immutable _ member rfl _ inside

 theorem prefix_padding (run : Run 0) (head : List Arm64.Instr) (safe : Word.Safe head (Reference.state 0 run.a run.target))
    (i : Nat) (bound : i < 64) : byteAt (stateAt run head).machine.mem run.a.source (run.a.n+i) = 10 := by
  rw [prefix_input run head safe (run.a.n+i) (by omega)]
  exact Contract.machine_padding (before 0) run.a _ _
    (Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.machine 0 run.a run.memory run.target run.machine) i bound

 theorem at_separate (run : Run 0) (s : Arm64.State) (base : s.x 6 = run.a.frames)
    (source : atSource s = run.a.source) (capacity : atCapacity s = BitVec.ofNat 64 (run.a.n+64)) :
    (atIndex s).toNat < (atCapacity s).toNat →
      ∀ j, j < 8 → atSource s+atIndex s ≠ s.x 6+2808+BitVec.ofNat 64 j := by
  intro inside j jb
  have small : run.a.n+64 < 2^64 := by have := run.contract.1; change run.a.n ≤ 16777214 at this; omega
  rw [capacity,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] at inside
  rw [source,base]
  have value : atIndex s = BitVec.ofNat 64 (atIndex s).toNat := by simp
  rw [value]
  have address : run.a.frames+2808+BitVec.ofNat 64 j = run.a.frames+BitVec.ofNat 64 (2808+j) := by
    rw [BitVec.ofNat_add,BitVec.add_assoc]
    rfl
  rw [address]
  exact source_frame_ne run _ _ inside (by omega)

#print axioms prefix_padding
#print axioms source_frame_ne
end SDscan.Split.HelperIdent
