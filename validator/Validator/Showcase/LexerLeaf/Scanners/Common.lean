import Validator.Showcase.LexerLeaf.Scanners.AtCall

/-!
[inferred] Caller frames remain live while summarized callees allocate fresh cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — fresh-cell and read-only footprints.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple

variable {a : EntryInput} {c t : Config} {f : Frame} {s u : State}

 theorem context_restrict (h : Context a c) (hm : t.state.mem = c.state.mem)
    (hi : t.state.initialized = c.state.initialized)
    (hd : distinct (t.frame.buffers.map (·.name)) = true)
    (subset : ∀ b ∈ t.frame.buffers, b ∈ c.frame.buffers) : Context a t := by
  refine ⟨?_,hd,?_,?_⟩
  · simpa only [hm] using h.1
  · intro b hb; exact h.2.2.1 b (subset b hb)
  · simpa only [hi] using h.2.2.2

 theorem at_source (source : Source a c) : Source a (atCallee a c dst i) := by
  constructor
  · apply context_restrict (t := atCallee a c dst i) source.1 rfl rfl
    · apply nodup_distinct
      change ("b" :: (c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup
      refine List.nodup_cons.mpr ⟨?_,?_⟩
      · intro hb
        obtain ⟨b,hb,hn⟩ := List.mem_map.mp hb
        exact source_pool_names source.2 source.1.2.1 b hb hn
      · exact (distinct_nodup source.1.2.1).sublist (List.Sublist.map _ List.filter_sublist)
    · intro b hb
      change b ∈ _ :: _ at hb
      rcases List.mem_cons.mp hb with rfl | hb
      · exact buffer_member source.2
      · exact (List.mem_filter.mp hb).1
  · rfl

 theorem at_inputs (a : EntryInput) (c : Config) (dst : Name) (i : BitVec 64) :
    Inputs (atCallee a c dst i) [("i@698",.bits .w64 i)] := by
  intro pair hp
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hp
  subst pair
  simp [atCallee,Frame.read,at_binding,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem read_old_cells (bounds : ∀ b ∈ f.bindings, b.cell < k)
    (cells : ∀ cell, cell < k → u.cells cell = s.cells cell) (name : Name) :
    f.read u name = f.read s name := by
  unfold Frame.read
  cases hb : f.binding name with
  | error msg => rfl
  | ok b => simp only [Bind.bind,Except.bind,cells b.cell (bounds b (binding_member hb))]

 theorem effect_of_alloc_read (ready : FrameReady fn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers)
    (h : AllocReadEffect (fn.params.flatMap paramNames) c.frame c.state t.state) :
    Effect fn c t (fun _ => False) := by
  have bound : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell :=
    fun b hb => (ready.2.2.2.2.1 b hb).1
  refine ⟨frame,callers,h.grows,h.fresh bound ready.2.2.2.2.2.2.2.2.1,
    (fun addr _ => ⟨congrFun h.memory addr,congrFun h.initialized addr⟩),
    (fun addr ha => by simpa only [h.initialized] using ha),h.outside,?_,?_⟩
  · intro name hn _; rw [frame]; exact h.params name hn
  · obtain ⟨delta,hd,hr⟩ := h.reads
    refine ⟨delta,hd,?_⟩
    intro e he hw j hj
    have := hr e he hw
    omega

def Live (c : Config) : Prop :=
  (∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) ∧
  (∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none) ∧
  0 < callRank c.frame.function ∧
  ∀ caller ∈ c.callers, 0 < callRank caller.frame.function

theorem Live.bounds (h : Live c) : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell := h.1
theorem Live.fresh (h : Live c) : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none := h.2.1
theorem Live.rank (h : Live c) : 0 < callRank c.frame.function := h.2.2.1
theorem Live.ranks (h : Live c) : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := h.2.2.2

theorem Live.of_alloc (live : Live c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect readonly c.frame c.state t.state) : Live t := by
  refine ⟨?_,?_,?_,?_⟩
  · simpa only [frame] using (fun b hb => Nat.lt_of_lt_of_le (live.bounds b hb) effect.grows)
  · exact effect.fresh live.bounds live.fresh
  · simpa only [frame] using live.rank
  · simpa only [callers] using live.ranks

theorem source_of_alloc (source : Source a c) (frame : t.frame = c.frame)
    (effect : AllocReadEffect readonly c.frame c.state t.state) : Source a t := by
  simpa only [Source,Context,frame,effect.memory,effect.initialized] using source

#print axioms effect_of_alloc_read
end Validator.Showcase.FragmentV1.Lexer.Scanners
