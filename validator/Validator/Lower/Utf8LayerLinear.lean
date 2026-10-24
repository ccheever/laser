import Validator.Lower.Utf8LayerInstr

/-!
[inferred] Relocated literal pools and straight-line composition are independent
of any image. Memory equality carries pool facts through every instruction.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional blocks.
-/
namespace Validator.Lower.Utf8Layer
open Showcase
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def point (base : Addr) (pc : Nat) : Addr := base + BitVec.ofNat 64 (4*pc)

theorem relocate (base : Addr) (pc dest : Nat) :
    point base pc + Utf8Layout.offset pc dest = point base dest := by
  unfold point Utf8Layout.offset
  rw [BitVec.sub_eq_add_neg, BitVec.add_comm (BitVec.ofNat 64 (4*dest)) (-BitVec.ofNat 64 (4*pc)),
    ← BitVec.add_assoc, ← BitVec.sub_eq_add_neg, BitVec.add_sub_cancel]

@[simp] theorem point_add (base : Addr) (pc n : Nat) :
    point base pc + BitVec.ofNat 64 (4*n) = point base (pc+n) := by
  simp [point, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

def ReadOnly : Arm64.Instr → Bool
  | .memory false .. | .pair false .. => false
  | _ => true

def Straight : Arm64.Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

theorem readOnly_mem (i : Arm64.Instr) (hi : ReadOnly i = true) (s : Arm64.State) :
    (Arm64.exec i s).mem = s.mem := by
  funext a
  apply Arm64.Conformance.exec_frame
  intro x n hx
  cases i <;> simp_all [ReadOnly, Arm64.Conformance.stores]
  all_goals split at hi <;> simp_all

theorem straight_pc (i : Arm64.Instr) (hi : Straight i = true) (s : Arm64.State) :
    (Arm64.exec i s).pc = s.pc+4 := by
  cases i <;> first | rfl | simp_all [Straight]

theorem straight_effect (xs : List Arm64.Instr) (hr : xs.all ReadOnly = true)
    (hs : xs.all Straight = true) (s : Arm64.State) :
    (execList xs s).mem = s.mem ∧
      (execList xs s).pc = s.pc + BitVec.ofNat 64 (4*xs.length) := by
  induction xs generalizing s with
  | nil => simp
  | cons i xs ih =>
    have hrs : ReadOnly i = true ∧ xs.all ReadOnly = true := by simpa using hr
    obtain ⟨ri,rs⟩ := hrs
    have hss : Straight i = true ∧ xs.all Straight = true := by simpa using hs
    obtain ⟨si,ss⟩ := hss
    obtain ⟨hm,hpc⟩ := ih rs ss (Arm64.exec i s)
    refine ⟨hm.trans (readOnly_mem i ri s), ?_⟩
    simp only [execList_cons, hpc, straight_pc i si, List.length_cons]
    have hn : 4*(xs.length+1) = 4+4*xs.length := by omega
    simp [hn, BitVec.ofNat_add, BitVec.add_assoc]

theorem lowerBase_properties (pool : List V128) (ps pc : Nat) (i : Showcase.Instr)
    (xs : List Arm64.Instr) (h : Utf8Layout.lowerBase pool ps pc i = .ok xs) :
    xs.length = 1 ∧ xs.all ReadOnly = true ∧ xs.all Straight = true := by
  cases i <;> try cases ‹IntOp› <;> try cases ‹VecOp›
  all_goals simp only [Utf8Layout.lowerBase] at h
  all_goals first
    | (split at h <;> (try contradiction) <;> cases h <;> simp [ReadOnly, Straight])
    | (cases h <;> simp [ReadOnly, Straight])

theorem lower_properties (pool : List V128) (ps pc : Nat) (i : FragmentExt.Instr)
    (xs : List Arm64.Instr) (h : Utf8Layout.lowerInstr pool ps pc i = .ok xs) :
    xs.length = Utf8Layout.instrSize i ∧ xs.all ReadOnly = true ∧ xs.all Straight = true := by
  cases i with
  | base i => exact lowerBase_properties pool ps pc i xs h
  | _ => simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h; subst xs
         simp [Utf8Layout.instrSize, ReadOnly, Straight, Utf8Layout.cmp]

def Pools (pool : List V128) (ps : Nat) (base : Addr) (m : Mem) : Prop :=
  ∀ v, v ∈ pool → m.readLE (point base (ps + 4*pool.findIdx (· == v))) 16 = v

theorem instr_simulation (pool : List V128) (ps pc : Nat) (base : Addr)
    (i : FragmentExt.Instr) (xs : List Arm64.Instr)
    (h : Utf8Layout.lowerInstr pool ps pc i = .ok xs)
    (s : Arm64.State) (hpc : s.pc = point base pc) (hp : Pools pool ps base s.mem) :
    view (execList xs s) = i.eval (view s) ∧
      (execList xs s).pc = point base (pc+Utf8Layout.instrSize i) ∧
      (execList xs s).mem = s.mem ∧ xs.length = Utf8Layout.instrSize i := by
  have hprops := lower_properties pool ps pc i xs h
  have heff := straight_effect xs hprops.2.1 hprops.2.2 s
  refine ⟨instr_correct pool ps pc i xs h s ?_, ?_, heff.1, hprops.1⟩
  · intro d v hi
    subst i
    have hv : v ∈ pool := by
      simp only [Utf8Layout.lowerInstr, Utf8Layout.lowerBase] at h
      split at h
      next hv => simpa using hv
      next => contradiction
    rw [hpc, relocate]
    exact hp v hv
  · rw [heff.2, hpc, hprops.1, point_add]

def Linear : FragmentExt.Stmt → Bool
  | .skip | .inst _ => true
  | .seq a b => Linear a && Linear b
  | _ => false

theorem linear_simulation (pool : List V128) (ps pc : Nat) (base : Addr)
    (p : FragmentExt.Stmt) (hl : Linear p = true) (xs : List Arm64.Instr)
    (h : Utf8Layout.lower pool ps pc p = .ok xs) (f : Nat)
    (s : Arm64.State) (hpc : s.pc = point base pc) (hp : Pools pool ps base s.mem) :
    FragmentExt.exec f p (view s) = some (view (execList xs s)) ∧
      (execList xs s).pc = point base (pc+Utf8Layout.size p) ∧
      (execList xs s).mem = s.mem ∧ xs.length = Utf8Layout.size p := by
  induction p generalizing pc xs s with
  | skip => simp only [Utf8Layout.lower, Except.ok.injEq] at h; subst xs; simp [FragmentExt.exec, Utf8Layout.size, hpc]
  | inst i =>
    obtain ⟨hv,hp,hm,hlen⟩ := instr_simulation pool ps pc base i xs (by simpa only [Utf8Layout.lower] using h) s hpc hp
    exact ⟨by simpa only [FragmentExt.exec] using congrArg some hv.symm, hp, hm, hlen⟩
  | seq a b ia ib =>
    have hab : Linear a = true ∧ Linear b = true := by simpa only [Linear, Bool.and_eq_true] using hl
    cases ha : Utf8Layout.lower pool ps pc a with
    | error e =>
      rw [Utf8Layout.lower, ha] at h
      change Except.error e = Except.ok xs at h
      cases h
    | ok as =>
      cases hb : Utf8Layout.lower pool ps (pc+Utf8Layout.size a) b with
      | error e =>
        rw [Utf8Layout.lower, ha] at h
        change (as ++ ·) <$> Utf8Layout.lower pool ps (pc+Utf8Layout.size a) b = Except.ok xs at h
        rw [hb] at h
        change Except.error e = Except.ok xs at h
        cases h
      | ok bs =>
        have hx : xs = as++bs := by
          rw [Utf8Layout.lower, ha] at h
          change (as ++ ·) <$> Utf8Layout.lower pool ps (pc+Utf8Layout.size a) b = Except.ok xs at h
          rw [hb] at h
          exact (Except.ok.inj h).symm
        subst xs
        obtain ⟨ea,pa,ma,la⟩ := ia pc hab.1 as ha s hpc hp
        obtain ⟨eb,pb,mb,lb⟩ := ib (pc+Utf8Layout.size a) hab.2 bs hb (execList as s) pa (ma ▸ hp)
        refine ⟨?_, ?_, ?_, ?_⟩
        · simp [FragmentExt.exec, ea, eb]
        · simpa only [execList_append, Utf8Layout.size, Nat.add_assoc] using pb
        · simpa only [execList_append] using mb.trans ma
        · simp [la,lb,Utf8Layout.size]
  | _ => simp [Linear] at hl

#print axioms linear_simulation
end Validator.Lower.Utf8Layer
