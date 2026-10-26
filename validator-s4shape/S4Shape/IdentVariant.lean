import S4Shape.Local
import S4Shape.IdentFrozenExact
import S4Shape.IdentAt
import S4Shape.IdentRun

-- @ref LLP 0002.003#118-s4-the-route — exact table-loop execution and unchanged at-call transport.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Showcase.FragmentV1.Lexer.Scanners IdentProof IdentProof.Frozen

/-- Exact V execution. The stop predicate reads the frozen entry
memory; relating table loads and the at lookahead to it is part of this row.
No successful-execution or assumed callee precondition occurs among its inputs. -/
def VariantIdentExact : Prop :=
  ∀ af av c d start limit, FrozenIdentEntry af c c start limit →
    EntryPair LaserFragment.fn_945 shapeIdent (Public af) c d →
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → TablesReady av d →
    ∃ result t n,
      Segment shapeProgram shapeIdent.body d .returned [u64 result] t n ∧
      AccessSafe shapeProgram av n { d with todo := .stmt shapeIdent.body :: d.todo } ∧
      ImmutablePreserved shapeProgram av d.state.mem t.state.mem ∧
      FirstStop (fun i => identAdmit af c.state.mem i limit) start limit result ∧
      Effect shapeIdent d t (fun _ => False)

theorem variant_ident_exact : VariantIdentExact := by
  intro af av c d start limit pre entries same contract tables
  rcases pre with ⟨entry,source,lower,upper,inputs⟩
  have context := entry_context source entries same contract tables
  have inputsV : Inputs d (tableInitialEnv start limit) := by
    intro pair member
    simp only [tableInitialEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact (entries.formals "start@811" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("start@811",u64 start) (by simp))
    · exact (entries.formals "limit@824" (by simp [LaserFragment.fn_945,paramNames])).symm.trans
        (inputs ("limit@824",u64 limit) (by simp))
  have upperV : limit ≤ av.n := by simpa only [same.2.2.2.2.1] using upper
  obtain ⟨result,final,n,path,safe,immutable,stop,effect⟩ :=
    table_function_run av d start limit context entries.variantReady inputsV lower upperV
  refine ⟨result,final,n,path,safe,immutable,?_,effect⟩
  rw [admit_of_entry source entries same limit upper]
  exact stop

#print axioms variant_ident_exact

end S4Shape
