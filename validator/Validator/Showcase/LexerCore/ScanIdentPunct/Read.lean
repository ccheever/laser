import Validator.Showcase.LexerCore.ScanIdentPunct.PunctAtoms
import Validator.Showcase.LexerCore.SourceFacts
import Validator.Showcase.LexerCore.ScanIdentPunct.Carry

/-!
[inferred] Execute the punctuation lookahead's real source guard and initialized
byte load. The source and complete read trace are retained through the route.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — safe initialized punctuation lookahead.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem look_guard_path (a : EntryInput) (c : Config) (initial : LexState) (start finish index : Nat) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (input : Inputs c [("$index374",u64 index)]) (bound : index < a.n+64)
    (todo : c.todo = .stmt lookGuard::rest) :
    Path a initial start finish c { c with todo := rest } := by
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  have sym : Symbolic.eval [("$index374",u64 index)] (sourceLengths a)
      (.binary .lt .unsigned (.local "$index374") (.len "b")) = .ok (.bool true) := by
    simp [Symbolic.eval,Symbolic.read_cons,sourceLengths,u64,unsigned_lt,Width.bits,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show index < 2^64 by omega),Nat.mod_eq_of_lt (show a.n+64 < 2^64 by omega),bound,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have actual := Symbolic.eval_sound (agrees_of_inputs input) (source_lengths src) _ _ sym
  have truth : evalBool c.frame c.state (.binary .lt .unsigned (.local "$index374") (.len "b")) = .ok true := by
    unfold evalBool; rw [actual]; rfl
  apply Split.Path.todoStep a live
  simp only [step,perform,todo,lookGuard_shape,performStmt,truth]
  rfl

theorem look_load_path (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available bad index : Nat) (byte left : BitVec 8) (rest : List Task)
    (live : LiveFrame LaserFragment.fn_934 c) (inv : ScanInvariant a c initial current start finish cursor available)
    (carried : Inputs c (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)])) (input : Inputs c [("$index374",u64 index)])
    (bound : index < a.n+64) (todo : c.todo = .stmt lookLoad::rest) :
    ∃ t, Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Inputs t (carry byte cursor finish bad ++ [("$callArgument366",.bits .w8 left)]) ∧
      Inputs t [("$loadField375",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 index)))] ∧ t.todo = rest := by
  let loadRO := argsRO [("$callArgument366",.bits .w8 left)]
  let env : Env := [("$index374",u64 index)]
  let env' : Env := ("$loadField375",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 index)))::env
  let fetch := Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem
  have maxInput : a.n ≤ 16777214 := inv.1.1.1.1
  have executed : Symbolic.execWith (Symbolic.readAtom LaserFragment.fn_934.locals loadRO (sourceLengths a) fetch)
      LaserFragment.fn_934.locals loadRO (sourceLengths a) env lookLoad = .ok (env',none) := by
    simp [lookLoad_shape,Symbolic.execWith,Symbolic.readAtom,Symbolic.eval,Symbolic.read_cons,env,env',fetch,
      Symbolic.byteFetch,loadRO,argsRO,argsExtra,extra,scanKeep,scanReadonly,u64,Value.asNat,Ty.accepts,Width.bits,
      Nat.mod_eq_of_lt (show index < 2^64 by omega),bound,BEq.beq,instBEqWidth.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.execRead_sound lexerS3 a lookLoad { c with todo := rest }
    live.shape live.distinct (agrees_of_inputs input) (source_lengths inv.1) (source_fetch inv.1) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tTodo : t.todo = rest := by cases checked.segment <;> assumption
  have restricted : ReadEffect scanReadonly c.frame c.state t.state :=
    ⟨effect.1.restrict (by intro n hn; exact List.mem_append_left _ (List.mem_append_left _ hn)),effect.2⟩
  have fullEffect : Effect LaserFragment.fn_934 c t (fun _ => False) :=
    effect_of_read live frame callers (by simpa only [scan_readonly] using restricted)
  have path := checked_path a c t initial start finish lookLoad rest todo checked fullEffect
  have localInv := invariant_of_local (t := { t with state := { t.state with accesses := c.state.accesses } })
    inv frame (effect.1.restrict (by intro n hn; exact List.mem_append_left _ hn))
  have localCarry := inputs_local (t := { t with state := { t.state with accesses := c.state.accesses } })
    carried frame effect.1 args_protected
  refine ⟨t,path,Split.live_after live path.effect,localInv,localCarry,?_,tTodo⟩
  apply inputs_of_agrees agree
  simp [env',Symbolic.read_cons]

#print axioms look_guard_path
#print axioms look_load_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
