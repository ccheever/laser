import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ParameterLoad

/-!
[inferred] The actual parameter loop activates only value-parameter registers.
Distinct checked register owners make every other home register stable.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose typed parameter loads in certified source order.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def loadParameter (frame : FunctionFrame) (param : Param) : Build Unit := do
  if let .value name := param then
    let h ← home frame name
    if let some reg := h.register then
      memoryAt true (← sizeOf h.ty) (homeRegister reg) 6 (frame.offset + h.offset)

def loadLoop (frame : FunctionFrame) (params : List Param) : Build Unit := do
  for param in params do loadParameter frame param

theorem parameterLoads_loop (fn : Function) (frame : FunctionFrame) :
    parameterLoads fn frame = loadLoop frame fn.params := by
  unfold parameterLoads loadLoop loadParameter
  congr 2
  funext param acc
  cases param with
  | inout names | buffer spec => all_goals rfl
  | value name =>
    simp only [bind_assoc]
    congr 1
    funext home
    cases home.register <;> simp only [bind_assoc, pure_bind]

theorem tail_loadParameter (frame : FunctionFrame) (param : Param) : Tail (loadParameter frame param) := by
  unfold loadParameter
  repeat' first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_memoryAt _ _ _ _ _
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
    | split

theorem tail_loadLoop (frame : FunctionFrame) (params : List Param) : Tail (loadLoop frame params) := by
  unfold loadLoop
  apply tail_bind _ _ ?_ (fun _ => tail_pure _)
  apply tail_forIn
  intro param acc
  exact tail_bind _ _ (tail_loadParameter _ _) (fun _ => tail_pure _)

theorem loadLoop_cons (frame : FunctionFrame) (param : Param) (params : List Param) :
    loadLoop frame (param :: params) = (do loadParameter frame param; loadLoop frame params) := by
  simp only [loadLoop, List.forIn_cons, bind_assoc, pure_bind]

theorem register_owner_unique (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (frame : FunctionFrame) (member : frame ∈ allocation.frames)
    (left right : Home) (lm : left ∈ frame.homes) (rm : right ∈ frame.homes)
    (r : Fin 31) (lr : left.register = some r) (rr : right.register = some r) : left = right := by
  classical
  by_cases same : left = right
  · exact same
  have different := same
  have pairwise := (valid.2.2.1 frame member).2.2.2.2.2.2.2.2.2
  have separate := pairwise_symmetric_mem frame.homes _ pairwise
    (fun a b rel q bq aq => rel q aq bq) left right lm rm different
  exact False.elim (separate r lr rr)

theorem allocated_not_base_scratch (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (frame : FunctionFrame) (member : frame ∈ allocation.frames)
    (home : Home) (hm : home ∈ frame.homes) (r : Fin 31) (register : home.register = some r) :
    r ≠ 6 ∧ r ≠ 17 := by
  have bounds := (allocated_register_bounds p allocation valid frame member home hm r register).1
  constructor
  · intro same
    have sameVal := congrArg Fin.val same
    change r.val = 6 at sameVal
    omega
  · intro same
    have sameVal := congrArg Fin.val same
    change r.val = 17 at sameVal
    omega

def CanonicalHomes (a : EntryInput) (frame : FunctionFrame) (s : FragmentV1Machine.State) : Prop :=
  ∀ home ∈ frame.homes, SlotInitialized s (homeAddress a frame home) ∧
    (home.indirect = false → s.machine.mem.readLE (homeAddress a frame home) 8 =
      valueBits (home.ty.read s.machine.mem (homeAddress a frame home)))

theorem load_parameter (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (frame : FunctionFrame) (member : frame ∈ image.allocation.frames)
    (names : (frame.homes.map (·.name)).Nodup) (storage : CanonicalHomes a frame s)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions) (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (param : Param) (start finish : Nat) (window : Window whole (loadParameter frame param) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧ t.machine.x 6 = s.machine.x 6 ∧
      (∀ home ∈ frame.homes, ∀ r, home.register = some r →
        t.machine.x r = if Param.value home.name = param then s.machine.mem.readLE (homeAddress a frame home) 8 else s.machine.x r) := by
  cases param with
  | inout ns | buffer spec =>
    all_goals
      change Window whole (pure ()) start finish at window
      have finishEq := window_pure whole () start finish window
      exact ⟨s, Word.Segment.refl image s, finishEq.symm ▸ pc, rfl, rfl, rfl, by intros; simp⟩
  | value name =>
    unfold loadParameter at window
    obtain ⟨home, found, window⟩ := window_lift whole _ _ start finish window
    have homeFacts := home_lookup frame name home found
    cases register : home.register with
    | none =>
      simp only [register] at window
      have finishEq := window_pure whole () start finish window
      refine ⟨s, Word.Segment.refl image s, finishEq.symm ▸ pc, rfl, rfl, rfl, ?_⟩
      intro other om r or
      have different : other.name ≠ name := by
        intro same
        have eq := key_injective Home.name frame.homes names other home om homeFacts.1 (same.trans homeFacts.2.symm)
        rw [eq, register] at or
        contradiction
      simp only [Param.value.injEq, different, ite_false]
    | some r =>
      simp only [register] at window
      obtain ⟨size, sizeFound, window⟩ := window_lift whole _ _ start finish window
      have sizeEq : size = scalarSize home.ty := Except.ok.inj (sizeFound.symm.trans
        (scalar_sizeOf home.ty (home_scalar p candidate image static frame member home homeFacts.1)))
      subst size
      have bounds := allocated_not_base_scratch p image.allocation static.allocation frame member home homeFacts.1 r register
      have direct := (allocated_register_bounds p image.allocation static.allocation frame member home homeFacts.1 r register).2
      obtain ⟨t, segment, tPC, loaded, memory, initialized, otherRegs⟩ :=
        typed_parameter_load p candidate image static a s whole labels all bytes gathered pools resolved frame member
          home homeFacts.1 r register snapshot base region noWrap (storage home homeFacts.1).1
          ((storage home homeFacts.1).2 direct) start finish window pc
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

theorem load_parameters (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (frame : FunctionFrame) (member : frame ∈ image.allocation.frames)
    (names : (frame.homes.map (·.name)).Nodup) (storage : CanonicalHomes a frame s)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions) (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (params : List Param) (start finish : Nat) (window : Window whole (loadLoop frame params) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧ t.machine.x 6 = s.machine.x 6 ∧
      (∀ home ∈ frame.homes, ∀ r, home.register = some r →
        t.machine.x r = if Param.value home.name ∈ params then s.machine.mem.readLE (homeAddress a frame home) 8 else s.machine.x r) := by
  induction params generalizing s start with
  | nil =>
    have action : loadLoop frame [] = pure () := rfl
    rw [action] at window
    have finishEq := window_pure whole () start finish window
    exact ⟨s, Word.Segment.refl image s, finishEq.symm ▸ pc, rfl, rfl, rfl, by intros; simp⟩
  | cons param params ih =>
    rw [loadLoop_cons] at window
    obtain ⟨_, middleByte, firstWindow, restWindow⟩ := window_bind whole _ _ (tail_loadParameter _ _)
      (fun _ => tail_loadLoop _ _) start finish window
    obtain ⟨u, firstSegment, uPC, uMemory, uInitialized, uBase, firstRegs⟩ :=
      load_parameter p candidate image static a s whole labels all bytes gathered pools resolved frame member names storage
        snapshot base region noWrap param start middleByte firstWindow pc
    have uStorage : CanonicalHomes a frame u := by
      simpa only [CanonicalHomes, uMemory, uInitialized, SlotInitialized] using storage
    obtain ⟨t, restSegment, tPC, tMemory, tInitialized, tBase, restRegs⟩ :=
      ih u uStorage (by rw [firstSegment.entry]; exact snapshot) (uBase.trans base)
        (by rw [firstSegment.entry]; exact region) middleByte restWindow uPC
    refine ⟨t, firstSegment.trans restSegment, tPC, tMemory.trans uMemory, tInitialized.trans uInitialized,
      tBase.trans uBase, ?_⟩
    intro home hm r register
    rw [restRegs home hm r register, uMemory]
    by_cases later : Param.value home.name ∈ params
    · simp only [later, ite_true, List.mem_cons, or_true]
    · rw [ite_eq_right later, firstRegs home hm r register]
      simp only [List.mem_cons, later, or_false]

#print axioms load_parameter
#print axioms load_parameters
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
