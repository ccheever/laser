import Validator.Showcase.LexerLeaf.Simple.DeclarationFrozen
import Validator.Showcase.LexerLeaf.Simple.At
import Validator.Showcase.FragmentV1Rules.ControlLoopEval
import Validator.Showcase.FragmentV1Rules.LoopSteps
import Validator.Showcase.FragmentV1Rules.Arithmetic
import Validator.Showcase.FragmentV1Rules.Clauses

/-!
[inferred] Small environments and checked execution for the declaration helper.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — read-only declaration effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
variable {a : EntryInput} {start limit cursor next : Nat} {c t : Config}

def declarationEnv (start limit cursor : Nat) : Env :=
  [("start@2849",u64 start),("limit@2862",u64 limit),("end@2895",u64 cursor)]

def declarationReadAtom (a : EntryInput) (m : Mem) :=
  controlReadAtom LaserFragment.fn_948.locals ["start@2849","limit@2862"] (sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)

theorem declaration_atom_load (a : EntryInput) (m : Mem) (env : Env)
    (dst buf : Name) (idx : Expr) (field : Name) (check : Check) :
    declarationReadAtom a m env (.load dst buf idx field check) = (do
      let i ← (← Symbolic.eval env (sourceLengths a) idx).asNat
      let v ← byteFetch "b" a.source (a.n+64) m buf i field
      let decl ← (LaserFragment.fn_948.locals.find? (·.name == dst)).toExcept
        "symbolic undeclared load destination"
      if dst ∈ ["start@2849","limit@2862"] then throw "symbolic load into protected parameter"
      else if decl.ty.accepts v then pure ((dst,v)::env,.normal)
      else throw "symbolic load type mismatch") := rfl

def declarationExec (a : EntryInput) (m : Mem) (env : Env) (stmt : Stmt) :=
  execControl (declarationReadAtom a m) LaserFragment.fn_948.locals
    ["start@2849","limit@2862"] (sourceLengths a) env stmt

def DeclarationFrame (a : EntryInput) (start limit : Nat) (c : Config) (cursor : Nat) : Prop :=
  Source a c ∧ c.frame.bindings.map (·.decl) = LaserFragment.fn_948.locals ∧
    CellDistinct c.frame ∧ Inputs c (declarationEnv start limit cursor)

theorem declaration_exec_sound (c : Config)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_948.locals)
    (distinct : CellDistinct c.frame) (source : Source a c)
    (agree : Agrees c.frame c.state env)
    (run : declarationExec a c.state.mem env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      ReadEffect ["start@2849","limit@2862"] c.frame c.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack flow c t :=
  execControlRead_sound lexerS3 a stmt c shape distinct agree (source_lengths source)
    (source_fetch source) run

theorem declaration_input_start (h : Inputs c (declarationEnv start limit cursor)) :
    c.frame.read c.state "start@2849" = .ok (u64 start) :=
  h ("start@2849",u64 start) (by simp [declarationEnv])

theorem declaration_input_limit (h : Inputs c (declarationEnv start limit cursor)) :
    c.frame.read c.state "limit@2862" = .ok (u64 limit) :=
  h ("limit@2862",u64 limit) (by simp [declarationEnv])

theorem declaration_input_cursor (h : Inputs c (declarationEnv start limit cursor)) :
    c.frame.read c.state "end@2895" = .ok (u64 cursor) :=
  h ("end@2895",u64 cursor) (by simp [declarationEnv])

theorem declaration_frame_of_read (h : DeclarationFrame a start limit c cursor)
    (frame : t.frame = c.frame)
    (effect : ReadEffect ["start@2849","limit@2862"] c.frame c.state t.state)
    (hread : t.frame.read t.state "end@2895" = .ok (u64 next)) :
    DeclarationFrame a start limit t next := by
  refine ⟨source_of_read h.1 frame effect,by simpa only [frame] using h.2.1,
    by simpa only [frame] using h.2.2.1,?_⟩
  intro pair hp
  simp only [declarationEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl | rfl | rfl
  · change t.frame.read t.state "start@2849" = .ok (u64 start)
    rw [frame]
    have he : c.frame.read t.state "start@2849" = c.frame.read c.state "start@2849" :=
      effect.1.2.2.2.2.2 _ (by simp)
    exact he.trans (declaration_input_start h.2.2.2)
  · change t.frame.read t.state "limit@2862" = .ok (u64 limit)
    rw [frame]
    have he : c.frame.read t.state "limit@2862" = c.frame.read c.state "limit@2862" :=
      effect.1.2.2.2.2.2 _ (by simp)
    exact he.trans (declaration_input_limit h.2.2.2)
  · exact hread

end Validator.Showcase.FragmentV1.Lexer.Simple
