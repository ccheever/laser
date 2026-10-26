import S4Shape.V2.Local
import S4Shape.IdentFrozenExact
import S4Shape.V2.IdentAt
import S4Shape.V2.IdentRun

-- @ref LLP 0002.003#118-s4-the-route — exact range-loop execution and unchanged at-call transport.
namespace S4Shape.V2
open S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Scanners V2.IdentProof S4Shape.IdentProof S4Shape.IdentProof.Frozen

/-- Exact V execution. The stop predicate reads the frozen entry
memory; relating source loads and the at lookahead to it is part of this row.
No successful-execution or assumed callee precondition occurs among its inputs. -/
def VariantIdentExact : Prop :=
  ∀ af av c d start limit, FrozenIdentEntry af c c start limit →
    EntryPair LaserFragment.fn_945 shapeIdent (Public af) c d →
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → PoolsReady av d →
    ∃ result t n,
      Segment shapeProgram shapeIdent.body d .returned [u64 result] t n ∧
      AccessSafe shapeProgram av n { d with todo := .stmt shapeIdent.body :: d.todo } ∧
      ImmutablePreserved shapeProgram av d.state.mem t.state.mem ∧
      FirstStop (fun i => identAdmit af c.state.mem i limit) start limit result ∧
      Effect shapeIdent d t (fun _ => False)

theorem variant_ident_exact : VariantIdentExact := by
  intro af av c d start limit pre entries same contract pools
  rcases pre with ⟨entry,source,lower,upper,inputs⟩
  have context := entry_context source entries same contract pools
  have inputsV : Inputs d (rangeInitialEnv start limit) := by
    intro pair member
    simp only [rangeInitialEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact (entries.formals "start@811" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("start@811",u64 start) (by simp))
    · exact (entries.formals "limit@824" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("limit@824",u64 limit) (by simp))
  have upperV : limit ≤ av.n := by simpa only [same.2.2.2.2.1] using upper
  obtain ⟨result,final,n,path,safe,immutable,stop,effect⟩ :=
    range_function_run av d start limit context entries.variantReady inputsV lower upperV
  refine ⟨result,final,n,path,safe,immutable,?_,effect⟩
  rw [admit_of_entry source entries same limit upper]
  exact stop

#print axioms variant_ident_exact

end S4Shape.V2
