import Validator.Lower.FragmentV1.RecipeSyntax
import Validator.Lower.FragmentV1.ZeroInit

/-!
[inferred] The exact spill-all builder uses compact full-slot accesses. Its
reload half preserves memory and initialization and restores each distinct
allocated register, including frames beyond the scaled-immediate range.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reload inactive caller homes before copying results.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def registerCode (layout : FunctionFrame) (load : Bool) (homes : List Home) : List Arm64.Instr :=
  homes.flatMap fun home => match home.register with
    | none => []
    | some r => compactMemoryAt load .x r 6 (layout.offset + home.offset)

theorem action_forList (xs : List α) (action : α → Certificate.Build Unit)
    (code : α → List Arm64.Instr) (h : ∀ x ∈ xs, ActionCode (action x) (code x)) :
    ActionCode (do for x in xs do action x) (xs.flatMap code) := by
  induction xs with
  | nil => exact action_pure
  | cons x xs ih =>
    intro s
    simp only [List.forIn_cons, StateT.run_bind, StateT.run_pure, bind_assoc]
    rw [h x (by simp) s]
    simp only [bind, Except.bind]
    have tail := ih (fun y hy => h y (by simp [hy]))
    have hx := tail {s with items := (code x).reverse.map Certificate.Item.instruction ++ s.items}
    simpa only [StateT.run_bind, StateT.run_pure, StateT.bind, StateT.pure, StateT.run, pure, Except.pure, bind, Except.bind,
      List.flatMap_cons, List.reverse_append, List.map_append, List.append_assoc] using hx

theorem registerCode_recipe (layout : FunctionFrame) (load : Bool) :
    ActionCode (Certificate.spill layout load) (registerCode layout load layout.homes) := by
  have aux (homes : List Home) : ActionCode (do
      for h in homes do
        if let some r := h.register then
          Certificate.slot load (Certificate.homeRegister r) layout h.offset)
      (registerCode layout load homes) := by
    induction homes with
    | nil => exact action_pure
    | cons home homes ih =>
      intro s
      simp only [List.forIn_cons, StateT.run_bind, StateT.run_pure]
      cases hr : home.register with
      | none =>
        simpa [hr, pure, Except.pure, bind, Except.bind, StateT.run,
          StateT.bind, StateT.pure, registerCode] using ih s
      | some r =>
        have hs := action_memoryAt load .x r 6 (layout.offset + home.offset) s
        change (Certificate.slot load (Certificate.homeRegister r) layout home.offset).run s = _ at hs
        simp only [bind, pure, StateT.run, StateT.bind, StateT.pure] at hs ⊢
        rw [hs]
        have tail := ih {s with items :=
          ((compactMemoryAt load .x r 6 (layout.offset + home.offset)).reverse.map Certificate.Item.instruction) ++ s.items}
        simpa [StateT.run, StateT.bind, StateT.pure, pure, Except.pure, bind, Except.bind,
          registerCode, hr, List.reverse_append, List.map_append, List.append_assoc] using tail
  exact aux layout.homes

theorem registerCode_cons (layout : FunctionFrame) (load : Bool) (home : Home) (homes : List Home) :
    registerCode layout load (home :: homes) =
      (match home.register with
        | none => []
        | some r => compactMemoryAt load .x r 6 (layout.offset + home.offset)) ++
      registerCode layout load homes := rfl

theorem registerCode_linear (layout : FunctionFrame) (load : Bool) (homes : List Home) :
    linear (registerCode layout load homes) = true := by
  induction homes with
  | nil => rfl
  | cons home homes ih =>
    rw [registerCode_cons]
    cases hr : home.register <;> simp [compactMemoryAt_linear, ih]

theorem execute_no_stores (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (h : ∀ i ∈ code, ∀ state, Arm64.Conformance.stores i state = []) :
    (Word.execute code s).initialized = s.initialized := by
  induction code generalizing s with
  | nil => rfl
  | cons i code ih =>
    rw [Word.execute, ih (Word.exec i s) (fun j hj => h j (by simp [hj]))]
    funext addr
    simp [Word.exec, written, h i (by simp)]

theorem constant_no_stores (r : Fin 31) (v : Addr) :
    ∀ i ∈ compactConstant r v, ∀ s, Arm64.Conformance.stores i s = [] := by
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals
    intro i hi state
    simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
    repeat' first | (rcases hi with hi | hi) | (subst i; rfl)
    all_goals rfl

theorem compactAddress_no_stores (dst base : Fin 31) (off : Nat) :
    ∀ i ∈ compactAddress dst base off, ∀ s, Arm64.Conformance.stores i s = [] := by
  intro i hi s
  rcases List.mem_append.mp hi with hc | ha
  · exact constant_no_stores dst _ i hc s
  · have he : i = add dst base dst := List.mem_singleton.mp ha
    subst i
    rfl

theorem compactLoad_no_stores (r base : Fin 31) (off : Nat) :
    ∀ i ∈ compactMemoryAt true .x r base off, ∀ s, Arm64.Conformance.stores i s = [] := by
  unfold compactMemoryAt
  split
  · intro i hi s
    have he : i = .memory true .x (reg r) (reg base) (.offset (BitVec.ofNat 64 off)) :=
      List.mem_singleton.mp hi
    subst i
    rfl
  · intro i hi s
    rcases List.mem_append.mp hi with ha | hm
    · exact compactAddress_no_stores 17 base off i ha s
    · have he : i = .memory true .x (reg r) (reg 17) (.offset 0) := List.mem_singleton.mp hm
      subst i
      rfl

theorem registerCode_no_stores (layout : FunctionFrame) (homes : List Home) :
    ∀ i ∈ registerCode layout true homes, ∀ s, Arm64.Conformance.stores i s = [] := by
  intro i hi s
  obtain ⟨home, _, hm⟩ := List.mem_flatMap.mp hi
  cases register : home.register with
  | none => simp [register] at hm
  | some r => exact compactLoad_no_stores r 6 _ i (by simpa [register] using hm) s

theorem registerCode_initialized (layout : FunctionFrame) (homes : List Home)
    (s : FragmentV1Machine.State) :
    (Word.execute (registerCode layout true homes) s).initialized = s.initialized :=
  execute_no_stores _ s (registerCode_no_stores layout homes)

theorem registerCode_mem (layout : FunctionFrame) (homes : List Home) (s : Arm64.State) :
    (Lower.execList (registerCode layout true homes) s).mem = s.mem := by
  induction homes generalizing s with
  | nil => rfl
  | cons home homes ih =>
    cases register : home.register with
    | none => simpa [registerCode, register] using ih s
    | some r =>
      simpa [registerCode, register, compactMemoryAt_load_mem] using
        ih (Lower.execList (compactMemoryAt true .x r 6 (layout.offset + home.offset)) s)

theorem registerCode_other (layout : FunctionFrame) (homes : List Home)
    (s : Arm64.State) (r : Fin 31) (scratch : r ≠ 17)
    (outside : ∀ home ∈ homes, home.register ≠ some r) :
    (Lower.execList (registerCode layout true homes) s).x r = s.x r := by
  induction homes generalizing s with
  | nil => rfl
  | cons home homes ih =>
    cases register : home.register with
    | none => simpa [registerCode, register] using ih s (fun h hm => outside h (by simp [hm]))
    | some q =>
      have distinct : r ≠ q := by
        intro he
        subst q
        exact outside home (by simp) register
      simp only [registerCode_cons, register, Lower.execList_append]
      rw [ih _ (fun h hm => outside h (by simp [hm]))]
      exact compactMemoryAt_load_other s .x q 6 r _ (by decide) distinct scratch

theorem registerCode_value (layout : FunctionFrame) (homes : List Home) (s : Arm64.State)
    (home : Home) (member : home ∈ homes) (r : Fin 31) (register : home.register = some r)
    (scratch : r ≠ 17)
    (nonbase : ∀ h ∈ homes, h.register ≠ some 6)
    (distinct : homes.Pairwise (fun a b => ∀ q, a.register = some q → b.register ≠ some q)) :
    (Lower.execList (registerCode layout true homes) s).x r =
      s.mem.readLE (s.x 6 + BitVec.ofNat 64 (layout.offset + home.offset)) 8 := by
  induction homes generalizing s with
  | nil => simp at member
  | cons head homes ih =>
    rcases List.mem_cons.mp member with he | hm
    · subst head
      simp only [registerCode_cons, register, Lower.execList_append]
      rw [registerCode_other layout homes _ r scratch
        (fun h hh => (List.pairwise_cons.mp distinct).1 h hh r register)]
      simpa only [Arm64.Size.bytes, BitVec.setWidth_eq] using
        compactMemoryAt_load s .x r 6 _ (by decide) (by decide)
    · cases hr : head.register with
      | none =>
        simpa [registerCode, hr] using ih s hm
          (fun h hh => nonbase h (by simp [hh])) distinct.tail
      | some q =>
        simp only [registerCode_cons, hr, Lower.execList_append]
        rw [ih _ hm (fun h hh => nonbase h (by simp [hh])) distinct.tail]
        have nq : (6 : Fin 31) ≠ q := by
          intro he
          subst q
          exact nonbase head (by simp) hr
        rw [compactMemoryAt_load_mem _ _ _ _ _ (by decide),
          compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nq (by decide)]

#print axioms registerCode_recipe
#print axioms registerCode_initialized
#print axioms registerCode_value

end Validator.Lower.FragmentV1.Simulation.Frames
