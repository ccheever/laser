import S4Shape.IdentBodyExec

-- @ref LLP 0002.003#118-s4-the-route — retain source/tables, live caller cells and exact cursor values through V's read-only loop.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {start limit cursor next : Nat}

structure TableContext (a : EntryInput) (c : Config) : Prop where
  source : VSource a c
  tables : TablesReady a c
  shape : c.frame.bindings.map (·.decl) = identLocals
  distinct : CellDistinct c.frame
  live : Live c
  names : Validator.Showcase.FragmentV1.distinct (c.frame.buffers.map (·.name)) = true

structure TableFrame (a : EntryInput) (start limit : Nat) (c : Config) (cursor : Nat)
    : Prop extends TableContext a c where
  inputs : Inputs c (tableEnv start limit cursor)

theorem TableFrame.with_todo (h : TableFrame a start limit c cursor) (todo : List Task) :
    TableFrame a start limit {c with todo} cursor :=
  ⟨⟨h.source,h.tables,h.shape,h.distinct,h.live,h.names⟩,h.inputs⟩

theorem TableContext.of_alloc (h : TableContext a c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect tableProtected c.frame c.state t.state) :
    TableContext a t := by
  refine ⟨?_,?_,by simpa only [frame] using h.shape,by simpa only [frame] using h.distinct,
    h.live.of_alloc frame callers effect,by simpa only [frame] using h.names⟩
  · simpa only [VSource,frame,effect.memory,effect.initialized] using h.source
  · simpa only [TablesReady,frame,effect.memory,effect.initialized] using h.tables

theorem table_cursor (h : TableFrame a start limit c cursor) : c.frame.read c.state "i@857" = .ok (u64 cursor) :=
  h.inputs ("i@857",u64 cursor) (by simp [tableEnv])

theorem table_limit_input (h : TableFrame a start limit c cursor) : c.frame.read c.state "limit@824" = .ok (u64 limit) :=
  h.inputs ("limit@824",u64 limit) (by simp [tableEnv])

theorem table_frame_of_alloc (h : TableFrame a start limit c cursor) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect tableProtected c.frame c.state t.state)
    (current : t.frame.read t.state "i@857" = .ok (u64 next)) : TableFrame a start limit t next := by
  refine ⟨h.toTableContext.of_alloc frame callers effect,?_⟩
  intro pair hp
  simp only [tableEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl
  · exact current
  · rw [frame,effect.params "start@811" (by simp [tableProtected])]
    exact h.inputs ("start@811",u64 start) (by simp [tableEnv])
  · rw [frame,effect.params "limit@824" (by simp [tableProtected])]
    exact h.inputs ("limit@824",u64 limit) (by simp [tableEnv])

theorem table_n_bound (h : TableContext a c) : a.n ≤ 16777214 := by
  have hn := h.source.1.1
  rw [shape_max_input] at hn
  exact hn

theorem table_invariants (h : TableFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state identAnn.invariants = .ok none := by
  have hn := table_n_bound h.toTableContext
  have hcursor : cursor < 2^64 := by omega
  have hlimit : limit < 2^64 := by omega
  simp [identAnn,checkClauses,evalBool,Validator.Showcase.FragmentV1.eval,Rewrite.bin,
    table_cursor h,table_limit_input h,unsigned_le,u64,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit,hc,Bind.bind,Except.bind,
    Pure.pure,Except.pure,Value.asBool]
  change cursor % 2^64 ≤ limit % 2^64
  rw [Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit]
  exact hc

theorem table_condition (h : TableFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    evalBool c.frame c.state (Rewrite.bin .lt (.local "i@857") (.local "limit@824")) = .ok (decide (cursor < limit)) := by
  have hn := table_n_bound h.toTableContext
  have hcursor : cursor < 2^64 := by omega
  have hlimit : limit < 2^64 := by omega
  simp [evalBool,Validator.Showcase.FragmentV1.eval,Rewrite.bin,table_cursor h,table_limit_input h,
    unsigned_lt,u64,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit,
    Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool]
  change (cursor % 2^64 < limit % 2^64) ↔ cursor < limit
  rw [Nat.mod_eq_of_lt hcursor,Nat.mod_eq_of_lt hlimit]

theorem table_rank (h : TableFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    Validator.Showcase.FragmentV1.eval c.frame c.state identAnn.rank = .ok (u64 (limit-cursor)) := by
  have hn := table_n_bound h.toTableContext
  have hlimit : limit < 2^64 := by omega
  simp [identAnn,Validator.Showcase.FragmentV1.eval,Rewrite.bin,table_cursor h,table_limit_input h,
    unsigned_sub,ofNat64_sub limit cursor hlimit hc,u64,Bind.bind,Except.bind,Pure.pure,Except.pure]

def tableCurrent (c : Config) : Nat := localNat c "i@857"

theorem table_current (h : TableFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    tableCurrent c = cursor := by
  have hn := table_n_bound h.toTableContext
  simp only [tableCurrent,localNat,table_cursor h,u64]
  exact Nat.mod_eq_of_lt (by omega)

#print axioms table_frame_of_alloc
#print axioms table_invariants
#print axioms table_condition
#print axioms table_rank
end S4Shape.IdentProof
