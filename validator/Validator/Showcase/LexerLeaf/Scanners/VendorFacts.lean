import Validator.Showcase.LexerLeaf.Scanners.VendorLocals

/-!
[inferred] Bounds for vendor whitespace scans, with the identifier end preserved.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked vendor loop annotations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit finish cursor : Nat}

def VendorBase (a : EntryInput) (start limit : Nat) (c : Config) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals ∧ CellDistinct c.frame ∧ Live c ∧
  1 < callRank c.frame.function ∧ (∀ caller ∈ c.callers, 1 < callRank caller.frame.function) ∧
  Inputs c [("start@3890",u64 start),("limit@3903",u64 limit)]

theorem VendorBase.source (h : VendorBase a start limit c) : Source a c := h.1
theorem VendorBase.shape (h : VendorBase a start limit c) : c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals := h.2.1
theorem VendorBase.distinct (h : VendorBase a start limit c) : CellDistinct c.frame := h.2.2.1
theorem VendorBase.live (h : VendorBase a start limit c) : Live c := h.2.2.2.1
theorem VendorBase.rank (h : VendorBase a start limit c) : 1 < callRank c.frame.function := h.2.2.2.2.1
theorem VendorBase.ranks (h : VendorBase a start limit c) : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := h.2.2.2.2.2.1
theorem VendorBase.inputs (h : VendorBase a start limit c) : Inputs c [("start@3890",u64 start),("limit@3903",u64 limit)] := h.2.2.2.2.2.2

theorem VendorBase.of_alloc (h : VendorBase a start limit c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect ["start@3890","limit@3903"] c.frame c.state t.state) :
    VendorBase a start limit t := by
  refine ⟨source_of_alloc h.source frame effect,by simpa only [frame] using h.shape,
    by simpa only [CellDistinct,frame] using h.distinct,h.live.of_alloc frame callers effect,
    by simpa only [frame] using h.rank,by simpa only [callers] using h.ranks,?_⟩
  intro pair hp
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl
  · rw [frame,effect.params _ (by simp)]; exact h.inputs _ (by simp)
  · rw [frame,effect.params _ (by simp)]; exact h.inputs _ (by simp)

def vendorEnv (start limit finish cursor : Nat) : Env :=
  [("start@3890",u64 start),("limit@3903",u64 limit),("end@4661",u64 finish),("j@4713",u64 cursor)]

def VendorFrame (a : EntryInput) (start limit finish : Nat) (c : Config) (cursor : Nat) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals ∧
  CellDistinct c.frame ∧ Live c ∧ Inputs c (vendorEnv start limit finish cursor)

theorem VendorFrame.source (h : VendorFrame a start limit finish c cursor) : Source a c := h.1
theorem VendorFrame.shape (h : VendorFrame a start limit finish c cursor) : c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals := h.2.1
theorem VendorFrame.distinct (h : VendorFrame a start limit finish c cursor) : CellDistinct c.frame := h.2.2.1
theorem VendorFrame.live (h : VendorFrame a start limit finish c cursor) : Live c := h.2.2.2.1
theorem VendorFrame.inputs (h : VendorFrame a start limit finish c cursor) : Inputs c (vendorEnv start limit finish cursor) := h.2.2.2.2

theorem vendor_input_cursor (h : Inputs c (vendorEnv start limit finish cursor)) :
    c.frame.read c.state "j@4713" = .ok (u64 cursor) := h ("j@4713",u64 cursor) (by simp [vendorEnv])

theorem vendor_frame_of_alloc (h : VendorFrame a start limit finish c cursor) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect ["start@3890","limit@3903"] c.frame c.state t.state)
    (input : t.frame.read t.state "j@4713" = .ok (u64 next))
    (endInput : t.frame.read t.state "end@4661" = .ok (u64 finish)) : VendorFrame a start limit finish t next := by
  refine ⟨source_of_alloc h.source frame effect,by simpa only [frame] using h.shape,
    by simpa only [CellDistinct,frame] using h.distinct,h.live.of_alloc frame callers effect,?_⟩
  intro pair hp
  simp only [vendorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl | rfl
  · rw [frame,effect.params _ (by simp)]; exact h.inputs _ (by simp [vendorEnv])
  · rw [frame,effect.params _ (by simp)]; exact h.inputs _ (by simp [vendorEnv])
  · exact endInput
  · exact input

theorem vendor_exec_sound (c : Config) (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_949.locals)
    (distinct : CellDistinct c.frame) (source : Source a c) (live : Live c) (agree : Agrees c.frame c.state env)
    (run : vendorExec a c.state.mem arg dst site env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect ["start@3890","limit@3903"] c.frame c.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  at_read_exec_sound c shape distinct source agree live.bounds live.fresh live.rank live.ranks run

private theorem vendor_invariants_symbolic (a : EntryInput) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    clauses (vendorEnv start limit finish cursor) (sourceLengths a) vendorAnnCode.invariants = .ok none := by
  have hbound : limit ≤ a.n+64 := by omega
  simp (disch := omega) [vendorAnnCode,vendorEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
    List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    u64,Width.bits,Nat.mod_eq_of_lt,hc,hbound]

private theorem vendor_rankchecks_symbolic (a : EntryInput) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    clauses (vendorEnv start limit finish cursor) (sourceLengths a) vendorAnnCode.rankChecks = .ok none := by
  simp (disch := omega) [vendorAnnCode,vendorEnv,sourceLengths,clauses,Symbolic.eval,Symbolic.read,
    List.find?,safe_size_sub,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]

private theorem vendor_rank_symbolic (a : EntryInput) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    Symbolic.eval (vendorEnv start limit finish cursor) (sourceLengths a) vendorAnnCode.rank = .ok (u64 (limit-cursor)) := by
  simp (disch := omega) [vendorAnnCode,vendorEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_sub,
    ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
  exact ofNat64_sub limit cursor (by omega) hc

theorem vendor_invariants (h : VendorFrame a start limit finish c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state vendorAnnCode.invariants = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (vendor_invariants_symbolic a start limit finish cursor h.source.1.1.1 hc hl)

theorem vendor_rankchecks (h : VendorFrame a start limit finish c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    checkClauses c.frame c.state vendorAnnCode.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ none
    (vendor_rankchecks_symbolic a start limit finish cursor h.source.1.1.1 hc hl)

theorem vendor_rank_value (h : VendorFrame a start limit finish c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    FragmentV1.eval c.frame c.state vendorAnnCode.rank = .ok (u64 (limit-cursor)) :=
  eval_sound (agrees_of_inputs h.inputs) (source_lengths h.source) _ _
    (vendor_rank_symbolic a start limit finish cursor h.source.1.1.1 hc hl)

theorem vendor_rank_sign (f : Frame) : rankSign f vendorAnnCode.rank = .ok .unsigned := rfl

def vendorBodyEnv (start limit finish cursor : Nat) : Env :=
  [("j@4713",u64 (cursor+1)),("$assignmentRhs236",u64 1),("$compoundPlace235",u64 cursor)] ++ vendorEnv start limit finish cursor

theorem vendor_body_exec (a : EntryInput) (m : Mem) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor < limit) (hl : limit ≤ a.n) :
    vendorBeforeExec a m (vendorEnv start limit finish cursor) vendorBodyCode = .ok (vendorBodyEnv start limit finish cursor,.normal) := by
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) := (BitVec.ofNat_add cursor 1).symm
  have hsafe := safe_size_add cursor 1 (by omega)
  change execControl _ _ _ _ _ vendorBodyCode = _
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,vendorBodyEnv,vendorEnv,Symbolic.eval,Symbolic.read,List.find?,sourceLengths,
      Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,Width.bits,u64,unsigned_add] <;>
      (first | rfl | constructor <;> rfl)

theorem vendor_body_cursor (start limit finish cursor : Nat) :
    Symbolic.read (vendorBodyEnv start limit finish cursor) "j@4713" = .ok (u64 (cursor+1)) := rfl

theorem vendor_body_finish (start limit finish cursor : Nat) :
    Symbolic.read (vendorBodyEnv start limit finish cursor) "end@4661" = .ok (u64 finish) := rfl

def vendorAdmit (a : EntryInput) (m : Mem) (cursor limit : Nat) : Bool :=
  decide (cursor < limit) && spaceByte (byteAt a m cursor)

macro "vendor_prep_finish" : tactic => `(tactic| (
  refine ⟨_,(by
    change execControl _ _ _ _ _ vendorPrepCode = _
    repeat' first
    | control_step
    | solve | simp (disch := omega) [*,vendorEnv,vendorAtom,atReadAtom,controlReadAtom,Symbolic.eval,Symbolic.read,
        List.find?,sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
        Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,bits_beq,
        unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,Nat.mod_eq_of_lt] <;>
        (first | rfl | constructor <;> rfl)),?_,?_,?_⟩
  · simp [*,vendorAdmit,spaceByte,byteAt,vendorEnv,Symbolic.read,List.find?,Option.toExcept,u64]
  · simp [vendorEnv,Symbolic.read,List.find?,Option.toExcept,u64]
  · simp [vendorEnv,Symbolic.read,List.find?,Option.toExcept,u64]))

theorem vendor_prep (a : EntryInput) (m : Mem) (start limit finish cursor : Nat)
    (hn : a.n ≤ 16777214) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    ∃ env, vendorBeforeExec a m (vendorEnv start limit finish cursor) vendorPrepCode = .ok (env,.normal) ∧
      Symbolic.read env "$shortCircuitResult225" = .ok (.bool (vendorAdmit a m cursor limit)) ∧
      Symbolic.read env "j@4713" = .ok (u64 cursor) ∧ Symbolic.read env "end@4661" = .ok (u64 finish) := by
  classical
  have hindex : cursor < a.n+64 := by omega
  by_cases hgap : cursor < limit
  · by_cases hs : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 32
    · vendor_prep_finish
    · by_cases ht : (m (a.source+BitVec.ofNat 64 cursor)).toNat = 9
      · vendor_prep_finish
      · vendor_prep_finish
  · vendor_prep_finish

#print axioms vendor_prep
end Validator.Showcase.FragmentV1.Lexer.Scanners
