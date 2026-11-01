import Layout.Dscan.SlicePR.RangeFacts
import Layout.Dscan.SlicePR.TagBasics

/-! [inferred] The supplied history typing tracks the bounded threshold pointer.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — align pool tags, concrete pointer values and the exact guarded byte bound.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def PoolInv (base : Addr) (env : Layout.AddressUse.Env) (s : Arm64.State) : Prop :=
  (NoPools env ∧ s.pc ≠ base+9352) ∨
  (OnlyPool1 env ∧ (s.pc = base+9352 ∨ s.pc = base+9356 ∨ s.pc = base+9360) ∧
    s.x 1 = base+24108 ∧ (s.readX 9).toNat < 309)

theorem pool_step (a : EntryInput) (env : Layout.AddressUse.Env) (s : MState) (i : Instr) (index : Nat)
    (bound : index < 4423) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index))
    (decoded : decode (WordTransport.wordAt 4 index) = some i)
    (facts : Static.Facts index i) (returns : ReturnGuard a i s)
    (range : RangeInv a.imageBase s.machine) (before : PoolInv a.imageBase env s.machine) :
    PoolInv a.imageBase (siteAfter env i) (Word.exec i s).machine := by
  rcases before with ⟨no,_notPool⟩ | ⟨only,position,pointer,small⟩
  · by_cases adr : ∃ page rd off, i = .adr page rd off
    · obtain ⟨page,rd,off,rfl⟩ := adr
      have shape : index = 2337 ∧ page = false ∧ rd = 1 ∧ off = 14760 := of_decide_eq_true facts.shape
      obtain ⟨rfl,rfl,rfl,rfl⟩ := shape
      apply Or.inr
      have small := range.2 pc
      refine ⟨?_,?_,?_,?_⟩
      · exact noPools_to_one env no
      · apply Or.inl
        change s.machine.pc+4 = a.imageBase+9352
        rw [pc]
        bv_omega
      · change (s.machine.writeX 1 (s.machine.pc+14760)).x 1 = a.imageBase+24108
        change s.machine.pc+14760 = a.imageBase+24108
        rw [pc]
        bv_omega
      · exact small
    · have notAdr : ∀ page rd off, i ≠ .adr page rd off := by
        intro page rd off equal
        exact adr ⟨page,rd,off,equal⟩
      apply Or.inl
      refine ⟨noPools_after env i no notAdr,?_⟩
      intro afterPC
      have previous := critical_predecessor a s i index bound pc facts returns 2338 (by simp [critical]) afterPC
      have indexEq : index = 2337 := by omega
      subst index
      have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.2.2.1)
      exact notAdr false 1 14760 actual
  · have tag1 := onlyPool1_read env only
    rcases position with first | middle | last
    · have indexEq := index_unique a.imageBase index 2338 (by omega) (by decide) (pc.symm.trans first)
      subst index
      have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.2.2.2.1)
      subst i
      apply Or.inr
      refine ⟨?_,?_,?_,?_⟩
      · have classified : site env poolInstruction = .indexed .poolLoad := by
          simp only [site,poolInstruction]
          rw [tag1]
          rfl
        change OnlyPool1 (siteAfter env poolInstruction)
        unfold siteAfter
        rw [classified]
        change OnlyPool1 (AddressUse.set env 10 .data)
        exact onlyPool1_set_other env only 10 (by decide)
      · apply Or.inr
        apply Or.inl
        change s.machine.pc+4 = a.imageBase+9356
        rw [first]
        bv_omega
      · change (Arm64.execMemory s.machine true .b 10 1 (.reg 9 .uxtx 0)).x 1 = _
        change s.machine.x 1 = a.imageBase+24108
        exact pointer
      · change ((Arm64.execMemory s.machine true .b 10 1 (.reg 9 .uxtx 0)).readX 9).toNat < 309
        change (s.machine.readX 9).toNat < 309
        exact small
    · have indexEq := index_unique a.imageBase index 2339 (by omega) (by decide) (pc.symm.trans middle)
      subst index
      have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.2.2.2.2.1)
      subst i
      apply Or.inr
      refine ⟨only,Or.inr (Or.inr ?_),pointer,small⟩
      change s.machine.pc+4 = a.imageBase+9360
      rw [middle]
      bv_omega
    · have indexEq := index_unique a.imageBase index 2340 (by omega) (by decide) (pc.symm.trans last)
      subst index
      have actual := Option.some.inj (decoded.symm.trans Static.threshold_words.2.2.2.2.2)
      subst i
      apply Or.inl
      refine ⟨?_,?_⟩
      · exact onlyPool1_clear env only
      · change s.machine.pc+4 ≠ a.imageBase+9352
        rw [last]
        bv_omega

theorem prefix_invariants {c : Candidate} {e : Entry c} (p : Pairing e) (run : OldExecution p)
    (typing : Typing run) (checked : check c = true) (k : Nat) (bound : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) :
    RangeInv p.a.imageBase s.machine ∧ PoolInv p.a.imageBase (typing.env k) s.machine := by
  induction k generalizing s with
  | zero =>
    have equal : p.initial = s := Option.some.inj reached
    subst s
    have pc : p.initial.machine.pc = p.a.imageBase := by
      have original := p.artifact.pc
      change p.initial.machine.pc = p.a.imageBase+0 at original
      bv_omega
    rw [typing.initial]
    refine ⟨⟨?_,?_⟩,Or.inl ⟨?_,?_⟩⟩
    · intro equal; rw [pc] at equal; exact False.elim (by bv_omega)
    · intro equal; rw [pc] at equal; exact False.elim (by bv_omega)
    · intro r
      by_cases link : r.val = 30 <;> simp [entryEnv,link]
    · rw [pc]; bv_omega
  | succ k ih =>
    rw [Word.run_add k 1] at reached
    cases prior : FragmentV1Machine.run k p.initial with
    | none => simp [prior] at reached
    | some previous =>
      rw [prior,Option.bind_some] at reached
      cases decoded : decode (previous.machine.mem.readLE previous.machine.pc 4) with
      | none => simp [FragmentV1Machine.run,FragmentV1Machine.step,Arm64.step,decoded] at reached
      | some i =>
        have next : Word.exec i previous = s := Option.some.inj (by
          simpa [FragmentV1Machine.run,Word.step_eq previous i decoded] using reached)
        subst s
        obtain ⟨index,inside,pc,word⟩ := prefix_word p run checked k (by omega) previous i prior decoded
        have facts := Static.facts index inside i word
        have guard := prefix_joint_guard p run k (by omega) previous i prior decoded
        have before := ih (by omega) previous prior
        have typed := (typing.step k (by omega) previous i prior decoded).2
        rw [typed]
        exact ⟨range_step p.a previous i index inside pc word facts guard.2 before.1,
          pool_step p.a (typing.env k) previous i index inside pc word facts guard.2 before.1 before.2⟩

#print axioms pool_step
#print axioms prefix_invariants
end Layout.Dscan.SlicePR
