import Validator.Showcase.LexerCore.RootPhysical.Front
import Validator.Showcase.LexerCore.RootPhysical.Header

/-!
[inferred] Skipping a blank physical line spends no token or indentation
credit. Increasing base refunds future-byte credit and retains the recovery reserve.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — charged-stack and recovery accounting on the blank edge.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit (Current RecoveryReserve)
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {s : LexState} {c t : Config} {count next : Nat}

def advanced (s : LexState) (next : Nat) : LexState := {raised s with base := next}

theorem budget_advance (budget : RootBudget a s count) (progress : s.base ≤ next) (bound : next ≤ a.n) :
    RootBudget a (advanced s next) count := by
  rcases budget with ⟨base,spent,future,⟨room,capacity⟩⟩
  change next ≤ a.n ∧ s.ntok + (count-1) + pendingNewline s ≤ 2*next ∧
    s.ntok + (count-1) + pendingNewline s + 2*(a.n-next) + 1 ≤ 2*a.n+1 ∧
    Credit a s.ntok ((count-1) + pendingNewline s + 2*(a.n-next) + 1)
  exact ⟨bound,by omega,by omega,by constructor <;> omega⟩

theorem reserve_advance (reserve : RecoveryReserve s count) (progress : s.base ≤ next) :
    RecoveryReserve (advanced s next) count := by
  intro zero
  have old := reserve zero
  change s.ntok + 2*(count-1) + pendingNewline s ≤ 2*next+1
  omega

theorem stack_advance (stack : IndentStack a c a.scratch count s.base)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized)
    (progress : s.base ≤ next) (bound : next ≤ a.n) :
    IndentStack a t a.scratch count next := by
  obtain ⟨lower,upper,paid,initialized,root,strict,sum,triangle⟩ := indent_same stack mem init
  exact ⟨lower,upper,bound,initialized,root,strict,by omega,by omega⟩

theorem blank_invariant (origin : RootInvariant a c s count)
    (current : Current a t (advanced s next) count)
    (mem : t.state.mem = c.state.mem) (init : t.state.initialized = c.state.initialized)
    (progress : s.base < next) (bound : next ≤ a.n) :
    RootInvariant a t (advanced s next) count := by
  rcases origin with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
  rcases current with ⟨afterBuf,live,scope,afterBound,afterReads,afterTokens,afterRefusals⟩
  refine ⟨afterBuf,afterBound,nref,?_,?_,?_,?_,afterTokens,afterRefusals,
    stack_advance (next := next) stack mem init (by omega) bound,budget_advance budget (by omega) bound⟩
  · change s.line+1 ≤ next
    omega
  · change s.depth ≤ next
    omega
  · change s.nref ≤ s.line+1
    omega
  · intro nv member
    rcases List.mem_append.mp member with state | member
    · exact afterReads nv (List.mem_append_left _ state)
    · rcases List.mem_singleton.mp member with rfl
      exact afterReads _ (by simp)

end Validator.Showcase.FragmentV1.Lexer.RootPhysical
