import Validator.Lower.FragmentV1.Refinement

/-!
[inferred] Express the completion monitors using raw Arm64.run prefixes.
Initialization is a byte-bit monitor of actual decoded stores, with no caller
provided initialization of writable storage.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — project the same execution to the uninstrumented ISA.
-/
namespace Validator.S3
open Showcase.FragmentV1 Lower.FragmentV1

/-- Initialized bytes after the stores in the first `fuel` raw ISA steps. -/
def initializedAt (initial : Addr → Bool) (raw : Arm64.State) : Nat → Addr → Bool
  | 0 => initial
  | fuel+1 => fun addr => initializedAt initial raw fuel addr ||
      match Arm64.run fuel raw with
      | none => false
      | some state => match Arm64.decode (state.mem.readLE state.pc 4) with
        | none => false
        | some instruction => FragmentV1Machine.written instruction state addr

theorem run_initialized (fuel : Nat) (s t : FragmentV1Machine.State)
    (h : FragmentV1Machine.run fuel s = some t) :
    t.initialized = initializedAt s.initialized s.machine fuel := by
  induction fuel generalizing t with
  | zero => exact congrArg FragmentV1Machine.State.initialized (Option.some.inj h).symm
  | succ fuel ih =>
    rw [Word.run_add fuel 1 s] at h
    cases hpfx : FragmentV1Machine.run fuel s with
    | none => simp [hpfx] at h
    | some mid =>
      simp only [hpfx, Option.bind_some] at h
      have hm := ih mid hpfx
      have rawPrefix : Arm64.run fuel s.machine = some mid.machine := by
        have hp := congrArg (Option.map FragmentV1Machine.State.machine) hpfx
        exact (FragmentV1Machine.run_projection fuel s).symm.trans hp
      cases decoded : Arm64.decode (mid.machine.mem.readLE mid.machine.pc 4) with
      | none => simp [FragmentV1Machine.run, FragmentV1Machine.step, Arm64.step, decoded] at h
      | some instruction =>
        have stepped := Word.step_eq mid instruction decoded
        have final : t = Word.exec instruction mid := by
          have ht : some (Word.exec instruction mid) = some t := by
            simpa only [FragmentV1Machine.run, stepped, Bind.bind, Option.bind] using h
          exact (Option.some.inj ht).symm
        subst t
        funext addr
        simp only [Word.exec, initializedAt, rawPrefix, decoded, hm]

/-- All raw data accesses are within permitted nonwrapping regions; reads use
only bytes initialized at entry or by an earlier actual store. -/
def RawDataSafe (a : EntryInput) (fuel : Nat) (raw : Arm64.State) : Prop :=
  ∀ k, k < fuel → ∀ state, Arm64.run k raw = some state →
    ∀ instruction, Arm64.decode (state.mem.readLE state.pc 4) = some instruction →
    ∀ access ∈ Lower.accesses instruction state,
    access.addr.toNat+access.bytes ≤ 2^64 ∧ ∃ region ∈ entryRegions lexerS3 a,
      region.NoWrap ∧ region.base.toNat ≤ access.addr.toNat ∧
      access.addr.toNat+access.bytes ≤ region.base.toNat+region.bytes ∧
      (if access.load then ∀ j, j < access.bytes →
        initializedAt (entryInitialized lexerS3 a) raw k (access.addr+BitVec.ofNat 64 j) = true
       else region.writable = true ∧ region.role ≠ .source ∧ region.role ≠ .constant)

theorem raw_data_safe (a : EntryInput) (fuel : Nat) (raw : Arm64.State)
    (h : FragmentV1Machine.DataSafe a fuel (FragmentV1Machine.lift lexerS3 a raw)) :
    RawDataSafe a fuel raw := by
  intro k hk state run instruction decoded access member
  have projected : (FragmentV1Machine.run k (FragmentV1Machine.lift lexerS3 a raw)).map
      FragmentV1Machine.State.machine = Arm64.run k raw :=
    FragmentV1Machine.run_projection k (FragmentV1Machine.lift lexerS3 a raw)
  rw [run] at projected
  cases instrumented : FragmentV1Machine.run k (FragmentV1Machine.lift lexerS3 a raw) with
  | none => simp [instrumented] at projected
  | some t =>
    have eq : t.machine = state := Option.some.inj (by simpa [instrumented] using projected)
    subst state
    have allowed := h.2 k hk t instrumented instruction decoded access member
    obtain ⟨accessNoWrap, region, hr, nowrap, lower, upper, permission⟩ := allowed
    have entry := Word.run_entry instrumented
    rw [entry] at hr
    refine ⟨accessNoWrap, region, hr, nowrap, lower, upper, ?_⟩
    have init : t.initialized = initializedAt (entryInitialized lexerS3 a) raw k :=
      run_initialized k _ t instrumented
    simpa only [init] using permission

/-- Fetch, first external return, SP and reserved-register monitors, all on
prefixes of the same raw ISA run. -/
def RawRunSafe (image : FragmentV1Machine.Artifact) (a : EntryInput)
    (fuel : Nat) (raw : Arm64.State) : Prop :=
  RawDataSafe a fuel raw ∧
  (∀ k, k < fuel → ∀ state, Arm64.run k raw = some state →
    FragmentV1Machine.CodePC image.words image.codeBitmap a.imageBase state.pc) ∧
  (∀ k, k ≤ fuel → ∀ state, Arm64.run k raw = some state →
    (k < fuel → FragmentV1Machine.InsideImage image.words a.imageBase state.pc) ∧
    (k = fuel → state.pc = raw.x 30 ∧ state.pc.toNat % 4 = 0 ∧
      ¬ FragmentV1Machine.InsideImage image.words a.imageBase state.pc)) ∧
  (∀ k, k ≤ fuel → ∀ state, Arm64.run k raw = some state → state.sp = raw.sp) ∧
  (∀ k, k ≤ fuel → ∀ state, Arm64.run k raw = some state →
    state.x 18 = raw.x 18 ∧ state.x 29 = raw.x 29 ∧
    ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → state.v r = raw.v r)

end Validator.S3
