import Validator.Showcase.LexerCore.ScanDecimal.Certificates
import Validator.Showcase.LexerCore.ScanHeader

/-!
[inferred] Loop metadata and initialized source reads survive each decimal
iteration. Annotation obligations are evaluated at the actual cursor.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked digit loop headers.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c t : Config} {cursor finish next : Nat}

structure Facts (a : EntryInput) (c : Config) (cursor finish : Nat) : Prop where
  shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals
  distinct : CellDistinct c.frame
  source : Source a c
  inputs : Inputs c (env cursor finish)

 theorem facts_todo (h : Facts a c cursor finish) (todo : List Task) :
    Facts a {c with todo := todo} cursor finish :=
  ⟨h.shape,h.distinct,h.source,h.inputs⟩

 theorem read_effect_params (effect : ReadEffect keep c.frame c.state t.state) :
    Hoare.CoreRules.ReadEffect (LaserFragment.fn_934.params.flatMap paramNames) c.frame c.state t.state := by
  refine ⟨⟨effect.1.1,effect.1.2.1,effect.1.2.2.1,rfl,effect.1.2.2.2.2.1,?_⟩,effect.2⟩
  intro name member
  apply effect.1.2.2.2.2.2 name
  rw [Scan.scan_readonly] at member
  exact List.mem_append_left _ member

 theorem facts_after (h : Facts a c cursor finish) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : ReadEffect keep c.frame c.state t.state)
    (cursorRead : t.frame.read t.state "i@1393" = .ok (u64 next)) : Facts a t next finish := by
  refine ⟨by simpa only [frame] using h.shape,by simpa only [frame] using h.distinct,
    Scan.source_of_read h.source frame effect,?_⟩
  intro nv member
  simp only [env,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact cursorRead
  · change t.frame.read t.state "end@1289" = .ok (u64 finish)
    rw [frame]
    have preserved : c.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" :=
      effect.1.2.2.2.2.2 "end@1289" (by simp [keep])
    exact preserved.trans (h.inputs ("end@1289",u64 finish) (by simp [env]))

 theorem exec_sound (a : EntryInput) (c : Config) (stmt : Stmt) (e e' : Env)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_934.locals)
    (distinct : CellDistinct c.frame) (source : Source a c) (inputs : Inputs c e)
    (run : exec a c.state.mem e stmt = .ok (e',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Agrees t.frame t.state e' ∧ ExitStack flow c t := by
  exact execControlRead_sound lexerS3 a stmt c shape distinct (agrees_of_inputs inputs)
    (Scan.source_lengths source) (Scan.source_fetch source) run

 theorem loop_invariants (k : Loop) (h : Facts a c cursor finish)
    (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    checkClauses c.frame c.state (ann k).invariants = .ok none := by
  have hi := h.inputs ("i@1393",u64 cursor) (by simp [env])
  have he := h.inputs ("end@1289",u64 finish) (by simp [env])
  have len := Scan.source_length h.source
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have cur64 : cursor < 2^64 := by omega
  have end64 : finish < 2^64 := by omega
  have len64 : a.n+64 < 2^64 := by omega
  rw [invariants_shape]
  simp [checkClauses,evalBool,FragmentV1.eval,hi,he,h.source.2,len64,u64,unsigned_le .w64,
      Value.asBool,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt cur64,
      Nat.mod_eq_of_lt end64,Nat.mod_eq_of_lt len64,hc,show finish ≤ a.n+64 from by omega,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem loop_rankchecks (k : Loop) (h : Facts a c cursor finish)
    (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    checkClauses c.frame c.state (ann k).rankChecks = .ok none := by
  have hi := h.inputs ("i@1393",u64 cursor) (by simp [env])
  have he := h.inputs ("end@1289",u64 finish) (by simp [env])
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have safe := safe_size_sub finish cursor hc (by omega)
  rw [rankchecks_shape]
  simp [checkClauses,evalBool,FragmentV1.eval,hi,he,u64,safe,Value.asBool,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem loop_rank (k : Loop) (h : Facts a c cursor finish)
    (hc : cursor ≤ finish) (hf : finish ≤ a.n) :
    eval c.frame c.state (ann k).rank = .ok (u64 (finish-cursor)) := by
  have hi := h.inputs ("i@1393",u64 cursor) (by simp [env])
  have he := h.inputs ("end@1289",u64 finish) (by simp [env])
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  have shape : (ann k).rank = .binary .sub .unsigned (.local "end@1289") (.local "i@1393") := by
    cases k <;> rfl
  rw [shape]
  simp [FragmentV1.eval,hi,he,u64,unsigned_sub .w64,ofNat64_sub finish cursor (by omega) hc,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem loop_rank_sign (k : Loop) (c : Config) : rankSign c.frame (ann k).rank = .ok .unsigned := by
  cases k <;> rfl
 theorem loop_extra (k : Loop) : (ann k).extraRanks = [] := by cases k <;> rfl
 theorem loop_iteration (k : Loop) : (ann k).iterationInvariants = [] := by cases k <;> rfl

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
