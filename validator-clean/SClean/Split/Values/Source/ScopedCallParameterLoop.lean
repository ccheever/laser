/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedCallParameterLoop.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.ScopedCallParameterLoad
import S4Homes.Recipe.CallRows.CallEntry.ParameterLoop

/-!
[inferred] Strengthen actual call-entry storage paths with public scope while
retaining the configured source, allocation and complete home-relation proofs.
-- @ref LLP 0002.003#118-s4-the-route — retain scope through private call setup and callee ingress.
-/
namespace SClean.Split.Values.Source.ScopedCall
open SPromote
open Validator
open Validator.Lower
open Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Alloc FragmentV1Machine
open S4Homes S4Homes.R3 S4Homes.Recipe S4Homes.Recipe.CallRows S4Homes.Recipe.CallRows.CallEntry
open Validator.Lower.FragmentV1.Recipe Simulation.Frames
open Simulation.Frames.CallEntry
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem load_parameter (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (frame : FunctionFrame) (member : frame ∈ image.allocation.frames)
    (param : Param)
    (names : (frame.homes.map (·.name)).Nodup) (storage : S4Homes.Recipe.CallRows.CallEntry.ParameterHomes a frame [param] s)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions) (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (start finish : Nat) (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.loadParameter frame param) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧ t.machine.x 6 = s.machine.x 6 ∧
      (∀ home ∈ frame.homes, ∀ r, home.register = some r →
        t.machine.x r = if Param.value home.name = param then s.machine.mem.readLE (homeAddress a frame home) 8 else s.machine.x r) := by
  cases param with
  | inout ns | buffer spec =>
    all_goals
      change S4Homes.Recipe.CallRows.CallEntry.Window whole (pure ()) start finish at window
      have finishEq := S4Homes.Recipe.CallRows.CallEntry.window_pure whole () start finish window
      exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, finishEq.symm ▸ pc, rfl, rfl, rfl, by intros; simp⟩
  | value name =>
    unfold S4Homes.Recipe.CallRows.CallEntry.loadParameter at window
    obtain ⟨home, found, window⟩ := S4Homes.Recipe.CallRows.CallEntry.window_lift whole _ _ start finish window
    have homeFacts := S4Homes.Recipe.CallRows.CallEntry.home_lookup frame name home found
    cases register : home.register with
    | none =>
      simp only [register] at window
      have finishEq := S4Homes.Recipe.CallRows.CallEntry.window_pure whole () start finish window
      refine ⟨s, PublicSegments.refl image scopeFrame codeBase s, finishEq.symm ▸ pc, rfl, rfl, rfl, ?_⟩
      intro other om r or
      have different : other.name ≠ name := by
        intro same
        have eq := key_injective Home.name frame.homes names other home om homeFacts.1 (same.trans homeFacts.2.symm)
        rw [eq, register] at or
        contradiction
      simp only [Param.value.injEq, different, ite_false]
    | some r =>
      simp only [register] at window
      have bounds := allocated_not_base_scratch p image.allocation static.allocation frame member home homeFacts.1 r register
      have direct := (allocated_register_bounds p image.allocation static.allocation frame member home homeFacts.1 r register).2
      obtain ⟨t, segment, tPC, loaded, memory, initialized, otherRegs⟩ :=
        typed_parameter_load scopeFrame codeBase p candidate image static smallFrame smallImage a s whole labels all bytes gathered pools resolved frame member
          home homeFacts.1 r register snapshot base region noWrap (storage home homeFacts.1 (by simp [homeFacts.2])) start finish window pc
      refine ⟨t, segment, tPC, memory, initialized, otherRegs 6 (Ne.symm bounds.1) (by decide), ?_⟩
      intro other om q otherRegister
      by_cases sameName : other.name = name
      · have sameHome := key_injective Home.name frame.homes names other home om homeFacts.1 (sameName.trans homeFacts.2.symm)
        subst other
        have sameReg : q = r := Option.some.inj (otherRegister.symm.trans register)
        subst q
        simpa only [homeFacts.2, ite_true] using loaded
      · have different : q ≠ r := by
          intro sameReg
          have sameHome := register_owner_unique p image.allocation static.allocation frame member other home om homeFacts.1 q
            otherRegister (sameReg ▸ register)
          exact sameName ((congrArg Home.name sameHome).trans homeFacts.2)
        have scratch := (allocated_not_base_scratch p image.allocation static.allocation frame member other om q otherRegister).2
        simpa only [Param.value.injEq, sameName, ite_false] using otherRegs q different scratch

theorem load_parameters (scopeFrame codeBase : Addr) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : S4Homes.Recipe.CallRows.Static p candidate image) (smallFrame : p.entry.frameBytes ≤ 32768) (smallImage : 4*image.intentions.length < 2^64) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (frame : FunctionFrame) (member : frame ∈ image.allocation.frames)
    (params : List Param)
    (names : (frame.homes.map (·.name)).Nodup) (storage : S4Homes.Recipe.CallRows.CallEntry.ParameterHomes a frame params s)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions) (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (start finish : Nat) (window : S4Homes.Recipe.CallRows.CallEntry.Window whole (S4Homes.Recipe.CallRows.CallEntry.loadLoop frame params) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, PublicSegments.Segment image scopeFrame codeBase s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧ t.machine.x 6 = s.machine.x 6 ∧
      (∀ home ∈ frame.homes, ∀ r, home.register = some r →
        t.machine.x r = if Param.value home.name ∈ params then s.machine.mem.readLE (homeAddress a frame home) 8 else s.machine.x r) := by
  induction params generalizing s start with
  | nil =>
    have action : S4Homes.Recipe.CallRows.CallEntry.loadLoop frame [] = pure () := rfl
    rw [action] at window
    have finishEq := S4Homes.Recipe.CallRows.CallEntry.window_pure whole () start finish window
    exact ⟨s, PublicSegments.refl image scopeFrame codeBase s, finishEq.symm ▸ pc, rfl, rfl, rfl, by intros; simp⟩
  | cons param params ih =>
    rw [S4Homes.Recipe.CallRows.CallEntry.loadLoop_cons] at window
    obtain ⟨_, middleByte, firstWindow, restWindow⟩ := S4Homes.Recipe.CallRows.CallEntry.window_bind whole _ _ (S4Homes.Recipe.CallRows.CallEntry.tail_loadParameter _ _)
      (fun _ => S4Homes.Recipe.CallRows.CallEntry.tail_loadLoop _ _) start finish window
    obtain ⟨u, firstSegment, uPC, uMemory, uInitialized, uBase, firstRegs⟩ :=
      load_parameter scopeFrame codeBase p candidate image static smallFrame smallImage a s whole labels all bytes gathered pools resolved frame member param names
        (fun home hm hp => storage home hm (by simpa only [List.mem_singleton] using List.mem_cons.mpr (Or.inl (List.mem_singleton.mp hp))))
        snapshot base region noWrap start middleByte firstWindow pc
    have uStorage : S4Homes.Recipe.CallRows.CallEntry.ParameterHomes a frame params u := by
      intro home hm hp
      simpa only [uInitialized, SlotInitialized] using storage home hm (List.mem_cons_of_mem _ hp)
    obtain ⟨t, restSegment, tPC, tMemory, tInitialized, tBase, restRegs⟩ :=
      ih u uStorage (by rw [(PublicSegments.erase firstSegment).entry]; exact snapshot) (uBase.trans base)
        (by rw [(PublicSegments.erase firstSegment).entry]; exact region) middleByte restWindow uPC
    refine ⟨t, PublicSegments.trans firstSegment restSegment, tPC, tMemory.trans uMemory, tInitialized.trans uInitialized,
      tBase.trans uBase, ?_⟩
    intro home hm r register
    rw [restRegs home hm r register, uMemory]
    by_cases later : Param.value home.name ∈ params
    · simp only [later, ite_true, List.mem_cons, or_true]
    · rw [ite_eq_right later, firstRegs home hm r register]
      simp only [List.mem_cons, later, or_false]

#print axioms load_parameters
end SClean.Split.Values.Source.ScopedCall
