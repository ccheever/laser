import SDscan.Split.InlineIdent.Replay.Memory
import STune.Split.Control.Bytes
import Validator.Lower.FragmentV1.Simulation.Frames.Canonical

/-! [inferred] Common stores preserve demanded bytes, including newly initialized full homes.
-- @ref LLP 0002.003#34-producers — a just-defined private word needs no equality premise for its old bytes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_common_store (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address) (plain : STune.Split.Control.plainMode mode)
    (scalar : size ≠ .q)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 = (Arm64.address target.machine (Recipe.reg rn) mode).1)
    (values : source.machine.x rt = target.machine.x rt)
    (related : SPromote.MemoryFrame.EqualOn domain source target) :
    SPromote.MemoryFrame.EqualOn domain
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
  have bytes := STune.Split.Control.common_store_bytes domain source target size rt rn rt rn mode mode plain plain scalar
    (fun address member => (related address member).1) addresses values
  have stores : Arm64.Conformance.stores (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine =
      Arm64.Conformance.stores (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine := by
    simp only [Arm64.Conformance.stores,addresses]
  intro address member
  refine ⟨bytes address member,?_⟩
  simp only [Word.exec,(related address member).2,SPromote.MemoryFrame.written_equal _ _ _ _ stores address]

theorem replay_common_written (source target : FragmentV1Machine.State) (size : Arm64.Size)
    (rt rn : Fin 31) (mode : Address) (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 = (Arm64.address target.machine (Recipe.reg rn) mode).1)
    (values : source.machine.x rt = target.machine.x rt) (byte : Nat) (bound : byte < size.bytes) :
    let address := (Arm64.address source.machine (Recipe.reg rn) mode).1+BitVec.ofNat 64 byte
    (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source).machine.mem address =
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target).machine.mem address ∧
    (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source).initialized address =
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target).initialized address := by
  constructor
  · change (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).mem _ =
      (Arm64.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).mem _
    rw [STune.Split.Control.store_memory_plain source.machine size rt rn mode plain scalar,
      STune.Split.Control.store_memory_plain target.machine size rt rn mode plain scalar,←addresses,←values]
    have small : size.bytes ≤ 2^64 := by cases size <;> decide
    rw [Simulation.Frames.writeLE_byte _ _ _ _ small byte bound,Simulation.Frames.writeLE_byte _ _ _ _ small byte bound]
  · have initialized (state : FragmentV1Machine.State) :
        (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) state).initialized
          ((Arm64.address state.machine (Recipe.reg rn) mode).1+BitVec.ofNat 64 byte) = true := by
      apply (exec_initialized_iff _ _ _).mpr
      exact Or.inr ⟨_,size.bytes,by simp [Arm64.Conformance.stores],byte,bound,rfl⟩
    rw [initialized source,addresses,initialized target]

theorem replay_store_memory (a : EntryInput) (before after : Nat) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address) (plain : STune.Split.Control.plainMode mode)
    (scalar : size ≠ .q)
    (addresses : (Arm64.address source.machine (Recipe.reg rn) mode).1 = (Arm64.address target.machine (Recipe.reg rn) mode).1)
    (values : source.machine.x rt = target.machine.x rt) (related : ReplayMemory a before source target)
    (homes : ∀ offset ∈ replayData.homes, ReplayHomeLive after offset →
      ReplayHomeLive before offset ∨ (size = .x ∧ (Arm64.address source.machine (Recipe.reg rn) mode).1 = a.frames+BitVec.ofNat 64 offset)) :
    ReplayMemory a after (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
  refine ⟨replay_common_store _ source target size rt rn mode plain scalar addresses values related.retained,?_⟩
  intro offset member needed byte bound
  rcases homes offset member needed with carried | ⟨rfl,address⟩
  · have previous := related.homes offset member carried byte bound
    exact replay_common_store (fun addr => addr = a.frames+BitVec.ofNat 64 (offset+byte)) source target size rt rn mode plain scalar addresses values
      (by intro addr equal; subst addr; exact previous) _ rfl
  · have current := replay_common_written source target .x rt rn mode plain (by decide) addresses values byte bound
    simpa only [address,BitVec.ofNat_add,BitVec.add_assoc] using current

#print axioms replay_store_memory
end SDscan.Split.InlineIdent
