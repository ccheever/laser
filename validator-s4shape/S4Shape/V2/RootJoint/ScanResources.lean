import S4Shape.V2.RootJoint.PreparedCalls
import S4Shape.V2.RootJoint.ScalarPair
import Validator.Showcase.LexerCore.RootIndentScan.ScanTail

-- @ref LLP 0002.003#118-s4-the-route — source scan resources at the actual helper return, before the refusal copy.
namespace S4Shape.V2.RootJoint.Indentation.Scan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan RootSplit.Structural RootSplit.Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Resources (a : EntryInput) (c : Config) (l : Line) (s : LexState)
    (count savedDepth refusal badCol : Nat) : Prop where
  facts : LineFacts a c l
  current : Current a c s count
  nref : s.nref = l.header.s.nref
  line : s.line = l.header.s.line+1
  base : s.base = l.header.s.base
  stack : IndentStack a c a.scratch count l.pos
  saved : SavedSnapshot a c l.header.count savedDepth s.base
  savedBound : savedDepth ≤ s.base
  refusalBound : refusal ≤ 7
  badLower : 1 ≤ badCol
  badUpper : badCol ≤ l.finish-s.base+1
  seen : s.seen ≤ l.finish-l.pos
  depth : s.depth ≤ savedDepth+(l.finish-l.pos)
  noSeen : s.seen = 0 → s.depth = savedDepth ∧ s.first = 0 ∧ s.second = 0
  success : refusal = 0 → 1 ≤ s.seen ∧ Ledger a (succeeded l s) count
  recovery : refusal ≠ 0 → Ledger a (recovered l s savedDepth) l.header.count
  credit : Credit a s.ntok (if refusal = 0 ∧ s.nref = 0 ∧ s.depth = 0 then 1 else 0)
  inputs : Inputs c [("$callResult267",u32 refusal),("bad_col@6782",u32 badCol)]

theorem resources_after_copy (before : Resources a c l s count savedDepth code badCol)
    (checked : Hoare.CoreRules.Checked lexerS3 a refusalCopy c .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t (fun _ => False))
    (kept : Keeps copyProtected c t)
    (refusal : Inputs t [("refusal@6753",u32 code)])
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ScannedReady a t l s count savedDepth code badCol := by
  have stateKept : Keeps stateKeep c t := by
    intro name member
    exact kept name (by
      simp only [stateKeep,LexState.names,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with ((rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl|rfl|rfl) <;>
        simp [copyProtected,fixedNames,LexState.names])
  have current := current_after_scalar before.current effect checked.immutable stateKept
  have lineInputs : Inputs t [("pos@5780",u64 l.pos),("end@5725",u64 l.finish),("next@5638",u64 l.next),
      ("tab@5805",.bool l.tab),("consumed@5293",u64 a.n)] := by
    intro nv member
    rw [kept nv.1 (by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl|rfl|rfl|rfl <;> simp [copyProtected,fixedNames])]
    exact before.facts.2.2.2.2.2.2.2.2.2 nv member
  have facts := line_facts_after before.current.1 before.facts checked.immutable lineInputs
  have mem : t.state.mem = c.state.mem := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1
  have initialized : t.state.initialized = c.state.initialized := funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2
  have levels (base : Addr) : levelIndent t base = levelIndent c base := by
    funext i; simp only [levelIndent,mem]
  have stack : IndentStack a t a.scratch count l.pos := by
    simpa only [IndentStack,LevelPrefix,Initialized,levels,initialized] using before.stack
  have saved : SavedSnapshot a t l.header.count savedDepth s.base := by
    obtain ⟨old,bound,inputs⟩ := before.saved
    refine ⟨?_,bound,?_⟩
    · simpa only [IndentStack,LevelPrefix,Initialized,levels,initialized] using old
    · intro nv member
      rw [kept nv.1 (by
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl <;> simp [copyProtected,fixedNames])]
      exact inputs nv member
  have scalar : Inputs t [("refusal@6753",u32 code),("bad_col@6782",u32 badCol)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact refusal _ (by simp)
    · rw [kept "bad_col@6782" (by simp [copyProtected])]
      exact before.inputs ("bad_col@6782",u32 badCol) (by simp)
  exact ⟨facts,current,before.nref,before.line,before.base,stack,saved,before.savedBound,before.refusalBound,
    before.badLower,before.badUpper,before.seen,before.depth,before.noSeen,before.success,before.recovery,before.credit,
    scalar,(normal_todo checked).trans todo⟩

#print axioms resources_after_copy
end S4Shape.V2.RootJoint.Indentation.Scan
