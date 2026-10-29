import STune.Split.Values.Assignments
import STune.Split.Values.Links

/-!
[inferred] A retained scalar store may route both its operands and its address
mode. Equality is established for actual addresses and actual written values.
-- @ref LLP 0002.003#34-producers — preserve actual bytes and initialization under indexed stores.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem common_store (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn dst base : Reg) (mode addr : Address)
    (scalar : size ≠ .q) (leftPlain : plain mode) (rightPlain : plain addr)
    (address : (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine base addr).1)
    (value : source.machine.readX rt = target.machine.readX dst)
    (memory : SPromote.MemoryFrame.EqualOn domain source target) :
    SPromote.MemoryFrame.EqualOn domain
      (Word.exec (.memory false size rt rn mode) source) (Word.exec (.memory false size dst base addr) target) := by
  intro byte member
  constructor
  · change (Arm64.exec (.memory false size rt rn mode) source.machine).mem byte =
      (Arm64.exec (.memory false size dst base addr) target.machine).mem byte
    rw [store_state source.machine size rt rn mode scalar leftPlain,
      store_state target.machine size dst base addr scalar rightPlain,address,value]
    exact SPromote.PrivateMemory.common_store domain source.machine.mem target.machine.mem
      (fun address member => (memory address member).1) _ _ _ byte member
  · have stores : Arm64.Conformance.stores (.memory false size rt rn mode) source.machine =
        Arm64.Conformance.stores (.memory false size dst base addr) target.machine := by
      simp only [Arm64.Conformance.stores,address]
    simp only [Word.exec,(memory byte member).2,SPromote.MemoryFrame.written_equal _ _ _ _ stores byte]

theorem paired_load (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (source target : Arm64.State) (size : Arm64.Size) (rt rn dst base : Reg) (mode addr : Address)
    (left : Holds values.source environment source) (right : Holds values.target environment target)
    (leftStable : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.source q))
    (rightStable : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.target q))
    (scalar : size ≠ .q) (leftPlain : plain mode) (rightPlain : plain addr)
    (read : loadValue source size rn mode = loadValue target size base addr) :
    ∃ nextEnvironment,
      Holds (Replay.update values.source rt.toNat (Replay.atom 2 index 0)) nextEnvironment
        (Arm64.exec (.memory true size rt rn mode) source) ∧
      Holds (Replay.update values.target dst.toNat (Replay.atom 2 index 0)) nextEnvironment
        (Arm64.exec (.memory true size dst base addr) target) ∧
      (∀ code, Based environment code → Based nextEnvironment code) := by
  let new : Environment := fun _ => loadValue source size rn mode
  refine ⟨SClean.Interpretation.extend environment index new,?_,?_,?_⟩
  · exact load_holds values.source environment index source new leftStable left size rt rn mode scalar leftPlain rfl
  · exact load_holds values.target environment index target new rightStable right size dst base addr scalar rightPlain read
  · exact fun code based => based_extend environment code index new based

#print axioms common_store
#print axioms paired_load
end STune.Split.Values
