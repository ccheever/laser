import SInline.Ident.BodyExec

-- @ref LLP 0002.003#118-s4-the-route — retain source/pools, live caller cells and exact cursor values through V's read-only loop.
namespace SInline.Ident
open S4Shape S4Shape.IdentProof Primitive
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {start limit cursor next : Nat}

structure RangeContext (a : EntryInput) (c : Config) : Prop where
  source : Primitive.VSource a c
  shape : c.frame.bindings.map (·.decl) = identLocals
  distinct : CellDistinct c.frame
  live : Live c
  names : Validator.Showcase.FragmentV1.distinct (c.frame.buffers.map (·.name)) = true

structure RangeFrame (a : EntryInput) (start limit : Nat) (c : Config) (cursor : Nat)
    : Prop extends RangeContext a c where
  inputs : Inputs c (rangeEnv start limit cursor)

theorem RangeFrame.with_todo (h : RangeFrame a start limit c cursor) (todo : List Task) :
    RangeFrame a start limit {c with todo} cursor :=
  ⟨⟨h.source,h.shape,h.distinct,h.live,h.names⟩,h.inputs⟩

theorem RangeContext.of_alloc (h : RangeContext a c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect readonly c.frame c.state t.state) :
    RangeContext a t := by
  refine ⟨?_,by simpa only [frame] using h.shape,by simpa only [frame] using h.distinct,
    h.live.of_alloc frame callers effect,by simpa only [frame] using h.names⟩
  · simpa only [Primitive.VSource,S4Shape.Callee.SourceView,frame,effect.memory,effect.initialized] using h.source

theorem range_cursor (h : RangeFrame a start limit c cursor) : c.frame.read c.state (names "i@857") = .ok (u64 cursor) :=
  h.inputs ((names "i@857"),u64 cursor) (by simp [rangeEnv])

theorem range_limit_input (h : RangeFrame a start limit c cursor) : c.frame.read c.state (names "limit@824") = .ok (u64 limit) :=
  h.inputs ((names "limit@824"),u64 limit) (by simp [rangeEnv])

theorem range_frame_of_alloc (h : RangeFrame a start limit c cursor) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect rangeProtected c.frame c.state t.state)
    (current : t.frame.read t.state (names "i@857") = .ok (u64 next)) : RangeFrame a start limit t next := by
  refine ⟨h.toRangeContext.of_alloc frame callers effect,?_⟩
  intro pair hp
  simp only [rangeEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl
  · exact current
  · rw [frame,effect.params (names "start@811") (by simp [rangeProtected])]
    exact h.inputs ((names "start@811"),u64 start) (by simp [rangeEnv])
  · rw [frame,effect.params (names "limit@824") (by simp [rangeProtected])]
    exact h.inputs ((names "limit@824"),u64 limit) (by simp [rangeEnv])

theorem range_n_bound (h : RangeContext a c) : a.n ≤ 16777214 := by
  have hn := h.source.1.1
  change a.n ≤ 16777214 at hn
  exact hn

theorem range_invariants (h : RangeFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state identAnn.invariants = .ok none := by
  have hn := range_n_bound h.toRangeContext
  have hcursor : cursor < 2^64 := by omega
  have hlimit : limit < 2^64 := by omega
  simp [identAnn,checkClauses,evalBool,Validator.Showcase.FragmentV1.eval,Rewrite.bin,
    range_cursor h,range_limit_input h,unsigned_le,u64,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit,hc,Bind.bind,Except.bind,
    Pure.pure,Except.pure,Value.asBool]
  change cursor % 2^64 ≤ limit % 2^64
  rw [Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit]
  exact hc

theorem range_condition (h : RangeFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    evalBool c.frame c.state (Rewrite.bin .lt (.local (names "i@857")) (.local (names "limit@824"))) = .ok (decide (cursor < limit)) := by
  have hn := range_n_bound h.toRangeContext
  have hcursor : cursor < 2^64 := by omega
  have hlimit : limit < 2^64 := by omega
  simp [evalBool,Validator.Showcase.FragmentV1.eval,Rewrite.bin,range_cursor h,range_limit_input h,
    unsigned_lt,u64,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool]
  change (cursor % 2^64 < limit % 2^64) ↔ cursor < limit
  rw [Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit]

theorem range_rank (h : RangeFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    Validator.Showcase.FragmentV1.eval c.frame c.state identAnn.rank = .ok (u64 (limit-cursor)) := by
  have hn := range_n_bound h.toRangeContext
  have hlimit : limit < 2^64 := by omega
  simp [identAnn,Validator.Showcase.FragmentV1.eval,Rewrite.bin,range_cursor h,range_limit_input h,
    unsigned_sub,ofNat64_sub limit cursor hlimit hc,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]

def rangeCurrent (c : Config) : Nat := localNat c (names "i@857")

theorem range_current (h : RangeFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    rangeCurrent c = cursor := by
  have hn := range_n_bound h.toRangeContext
  simp only [rangeCurrent,localNat,range_cursor h,u64]
  exact Nat.mod_eq_of_lt (by omega)

#print axioms range_frame_of_alloc
#print axioms range_invariants
#print axioms range_condition
#print axioms range_rank
end SInline.Ident
