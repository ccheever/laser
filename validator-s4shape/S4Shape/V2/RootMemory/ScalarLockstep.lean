import S4Shape.V2.RootMemory.Stages
import Validator.Showcase.LexerCore.Rules.Pure

-- @ref LLP 0002.003#118-s4-the-route — replay finite literal scalar groups with explicit current reads and protected names.
namespace S4Shape.V2.RootMemory.ScalarLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxHeartbeats 2000000

structure Prefix (p : Program) (fn : Function) (readonly : List Name) (c t : Config) where
  count : Nat
  path : Steps p count c t
  frame : t.frame = c.frame
  callers : t.callers = c.callers
  effect : LocalEffect c.frame readonly c.state t.state
  live : LiveFrame fn t

/-- This lifts a checked finite scalar certificate, not a transformation pass.
The certificate names the literal statement and its two symbolic environments. -/
theorem block (p : Program) (a : EntryInput) (fn : Function) (readonly : List Name)
    (c : Config) (stmt : Stmt) (env finalEnv : Symbolic.Env)
    (live : LiveFrame fn c) (reads : Symbolic.Agrees c.frame c.state env)
    (executed : Symbolic.exec fn.locals readonly Symbolic.noLengths env stmt = .ok (finalEnv,none))
    (todo : c.todo = .stmt stmt :: rest) :
    ∃ t, Nonempty (Prefix p fn readonly c t) ∧ Symbolic.Agrees t.frame t.state finalEnv ∧ t.todo = rest := by
  let d := {c with todo := rest}
  obtain ⟨t,checked,frame,effect,agree⟩ := Symbolic.exec_sound p a stmt d live.shape live.distinct
    reads (Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have tail : t.todo = rest := by cases checked.segment <;> assumption
  have path : Steps p checked.count c t := (Split.restore_todo todo) ▸ checked.segment.path
  exact ⟨t,⟨⟨checked.count,path,frame,callers,effect,live.local frame callers effect⟩⟩,agree,tail⟩

def Prefix.variant (prefix_ : Prefix shapeProgram fn readonly c t) : ByteLockstep.Prefix allowed c t :=
  ⟨prefix_.count,prefix_.path,CallLockstep.quiet prefix_.effect.2.1 prefix_.effect.2.2.1 prefix_.effect.2.2.2.1⟩

theorem public_equal (before : PublicEqual visible c d)
    (frozen : Prefix lexerS3 fnF readonlyF c t) (variant : Prefix shapeProgram fnV readonlyV d u) :
    PublicEqual visible t u := by
  intro addr member
  obtain ⟨bytes,initialized⟩ := before addr member
  exact ⟨(congrFun frozen.effect.2.1 addr).trans (bytes.trans (congrFun variant.effect.2.1 addr).symm),
    (congrFun frozen.effect.2.2.1 addr).trans (initialized.trans (congrFun variant.effect.2.2.1 addr).symm)⟩

theorem reads_equal {names : List Name} (reads : ∀ name ∈ names, c.frame.read c.state name = d.frame.read d.state name)
    (frozen : Prefix lexerS3 fnF readonlyF c t) (variant : Prefix shapeProgram fnV readonlyV d u)
    (protectedF : ∀ name ∈ names, name ∈ readonlyF) (protectedV : ∀ name ∈ names, name ∈ readonlyV) :
    ∀ name ∈ names, t.frame.read t.state name = u.frame.read u.state name := by
  intro name member
  rw [frozen.frame,variant.frame,frozen.effect.2.2.2.2.2 name (protectedF name member),
    variant.effect.2.2.2.2.2 name (protectedV name member)]
  exact reads name member

#print axioms block
#print axioms public_equal
end S4Shape.V2.RootMemory.ScalarLockstep
