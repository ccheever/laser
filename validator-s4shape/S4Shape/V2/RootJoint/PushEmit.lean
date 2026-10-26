import S4Shape.V2.RootJoint.DirectContract
import S4Shape.V2.RootJoint.PushStores
import S4Shape.V2.RootJoint.PreparedCalls

-- @ref LLP 0002.003#118-s4-the-route — consume direct push emit execution and both callers' preserved code fields.
namespace S4Shape.V2.RootJoint.Indentation.PushEmit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def emitted (s : LexState) : LexState := {s with ntok := s.ntok + (if s.nref=0 then 1 else 0)}
def Post (a : EntryInput) (s : LexState) (count base : Nat) (c d t u : Config) : Prop :=
  Current a t (emitted s) count ∧ Stages.StatePair a (.afterSnapshot base) t u ∧
  Effect LaserFragment.fn_935 c t (TokenRange a s.ntok (if s.nref=0 then 1 else 0)) ∧
  Effect shapeRoot d u (rootWrites a) ∧
  Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
  ∀ name, name ≠ "s@5117.ntok" → t.frame.read t.state name = c.frame.read c.state name

def Calls : Prop := ∀ {restF restV : List Task}, ∀ (a : EntryInput) (c d : Config) (s : LexState) (count base : Nat)
    (current : Current a c s count) (credit : Credit a s.ntok 1)
    (pair : Stages.StatePair a (.afterSnapshot base) c d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),
      ("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: restF)
    (todoV : d.todo = .stmt ChangeCode.pushCall :: restV),
    DirectCalls.Resumed a c d (Post a s count base c d) restF restV

theorem replay (calls : Calls) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (credit : Credit a s.ntok 1) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (arguments : Inputs c [("$callArgument196",u32 7),("$callArgument197",u64 s.base),("$callArgument198",u64 s.base),("$callArgument199",u64 1)])
    (codesF : Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt pushCall :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt ChangeCode.pushCall :: ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) :
    ∃ t u, Path a c t ∧ VariantPath a shapeRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t u ∧ LineContext a t l (emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo = afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n) := by
  obtain ⟨t,u,pathF,pathV,after,tailF,tailV⟩ :=
    calls a c d s count l.header.s.base ctx.current credit pair arguments codesV todoF todoV
  rcases after with ⟨current,paired,effectF,effectV,codesV,reads⟩
  have context := ctx.token_move pathF current effectF current.2.2.2.1.1 (fun name member => reads name (by
    simp only [carryNames,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> decide))
  have afterStack := token_effect_stack a c t s.ntok (if s.nref=0 then 1 else 0) ctx.current.1
    current.2.2.2.1.1 effectF (levelsRegion a) (levels_region_member a) (by intro equal; cases equal) rfl count l.pos stack
  have codes : Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [reads nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> decide)]
    exact codesF nv member
  exact ⟨t,u,pathF,pathV,paired,context,afterStack,codes,codesV,
    tailF,tailV⟩

#print axioms replay
end S4Shape.V2.RootJoint.Indentation.PushEmit
