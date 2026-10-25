import Validator.Showcase.LexerLeaf.Scanners.TemplateBodyProgress
import Validator.Showcase.LexerLeaf.Scanners.TemplateChecks
import Validator.Showcase.FragmentV1Rules.SafeLoops

/-!
[inferred] Scope-local template headers retain cumulative effects and a charged frame map.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite checked template loops.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c t : Config} {start limit scratch slots frames cursor : Nat} {model : Depths}

def TemplateState (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (c : Config)
    (cursor frames : Nat) (model : Depths) : Prop :=
  c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals ∧ CellDistinct c.frame ∧
    TemplateRelation a before scratch slots c.frame c.state model ∧ c.callers = before.callers ∧
    Inputs c (quoteEnv start limit scratch frames cursor) ∧ TemplateModel start limit cursor frames model

theorem TemplateState.shape (h : TemplateState a before start limit scratch slots c cursor frames model) : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals := h.1
theorem TemplateState.distinct (h : TemplateState a before start limit scratch slots c cursor frames model) : CellDistinct c.frame := h.2.1
theorem TemplateState.rel (h : TemplateState a before start limit scratch slots c cursor frames model) : TemplateRelation a before scratch slots c.frame c.state model := h.2.2.1
theorem TemplateState.scope (h : TemplateState a before start limit scratch slots c cursor frames model) : c.callers = before.callers := h.2.2.2.1
theorem TemplateState.inputs (h : TemplateState a before start limit scratch slots c cursor frames model) : Inputs c (quoteEnv start limit scratch frames cursor) := h.2.2.2.2.1
theorem TemplateState.inv (h : TemplateState a before start limit scratch slots c cursor frames model) : TemplateModel start limit cursor frames model := h.2.2.2.2.2

def templateTestEnv (start limit scratch frames cursor : Nat) : Env :=
  ("$rhs7",u64 limit)::("$lhs6",u64 cursor)::quoteEnv start limit scratch frames cursor

theorem template_prep_exec (a : EntryInput) (snapshot : Mem) (start limit scratch slots frames cursor : Nat) (model : Depths) :
    templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templatePrepCode =
      .ok ((templateTestEnv start limit scratch frames cursor,model),.normal) := rfl

theorem template_prep_known (start limit scratch frames cursor : Nat) :
    TemplateKnown (templateTestEnv start limit scratch frames cursor) start limit scratch frames cursor := by
  intro pair hp
  simp only [quoteEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
  rcases hp with rfl|rfl|rfl|rfl|rfl <;> rfl

theorem template_test (facts : TemplateState a before start limit scratch slots c cursor frames model)
    (agree : Agrees c.frame c.state (templateTestEnv start limit scratch frames cursor))
    (source : Source a before) (tokens : Tokens a before) (hl : limit ≤ a.n) :
    evalBool c.frame c.state templateCondCode = .ok (decide (cursor < limit)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc := facts.inv.2.1
  have hr : Symbolic.eval (templateTestEnv start limit scratch frames cursor) (templateLengths a) templateCondCode = .ok (.bool (decide (cursor < limit))) := by
    simp (disch := omega) [templateCondCode,templateTestEnv,Symbolic.eval,Symbolic.read,List.find?,unsigned_lt,
      u64,Width.bits,Nat.mod_eq_of_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [eval_sound agree (template_lengths (template_relation_source source facts.rel) (template_relation_tokens tokens facts.rel)) _ _ hr]
  rfl

theorem template_current (facts : TemplateState a before start limit scratch slots c cursor frames model)
    (source : Source a before) (hl : limit ≤ a.n) : quoteCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc := facts.inv.2.1
  have input := facts.inputs ("i@1597",u64 cursor) (by simp [quoteEnv])
  simp only [quoteCurrent,input,u64,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)

def TemplateReturn (start limit : Nat) (vs : List Value) : Prop :=
  vs = [.bool false,u64 0] ∨ ∃ finish, vs = [.bool true,u64 finish] ∧ start < finish ∧ finish ≤ limit

def TemplateHeader (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor frames model previous, TemplateState a before start limit scratch slots c cursor frames model ∧
    c.todo = .loopHead templatePrepCode templateCondCode templateAnnCode templateBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit+1-cursor < old)

def TemplateDone (a : EntryInput) (before : Config) (start limit scratch slots : Nat) (tail : List Task) (c : Config) : Prop :=
  (c.todo = tail ∧ ∃ model, TemplateRelation a before scratch slots c.frame c.state model) ∨
    ∃ vs, TemplateReturn start limit vs ∧ PendingReturn vs c ∧ ∃ model, TemplateRelation a before scratch slots c.frame c.state model

private theorem template_todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) : {c with todo := todo} = c := by cases c; simp_all

end Validator.Showcase.FragmentV1.Lexer.Scanners
