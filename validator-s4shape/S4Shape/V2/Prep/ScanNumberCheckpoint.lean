import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.ScanDecimal.Overflow
import Validator.Showcase.LexerCore.ScanDecimal.Number

-- @ref LLP 0002.003#118-s4-the-route — construct number_overflows admission from the actual numeric loops, including their NumberSlice proof, without adding it to ScanPre.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {entry c : Config} {initial current : LexState}
  {start finish begin available : Nat}

 theorem scan_number_checkpoint
    (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish begin available)
    (known : Inputs c (ScanDecimal.tokenEnv begin begin finish initial.base))
    (inside : begin < finish) (digit : digitByte (byteAt a c.state.mem begin) = true)
    (pending : c.todo = .stmt ScanDecimal.arm :: tail) :
    ∃ (t : Config) (next : Nat) (flag : Bool), ScanSplit.Path a initial start finish c t ∧
      begin < next ∧ next ≤ finish ∧
      ((flag = false) ∨ (flag = true ∧ ∃ p, ScanSplit.Path a initial start finish t p ∧
        SizeSiteFacts .number LaserFragment.fn_934 scanMutable a entry p)) := by
  obtain ⟨t,next,flag,path,tLive,tInv,tKnown,flagRead,advance,upper,number,todo⟩ :=
    ScanDecimal.number_path a c initial current start finish begin available tail live inv known inside digit pending
  refine ⟨t,next,flag,path,advance,upper,?_⟩
  cases accepted : flag with
  | false => exact Or.inl rfl
  | true =>
    have read : Inputs t [("exponent@2293",.bool true)] := by simpa only [accepted] using flagRead
    obtain ⟨p,pPath,pLive,pInv,pKnown,pMem,arguments,pTodo⟩ :=
      ScanDecimal.overflow_to_call a t initial current start finish begin next available
        (.stmt ScanDecimal.kind :: tail) tLive tInv tKnown read todo
    have pNumber : NumberSlice a p.state.mem begin next := by
      rw [pMem]
      exact number accepted
    have pReached := reached.trans (path.steps.trans pPath.steps)
    have pFrame : p.frame = entry.frame := pPath.effect.1.trans (path.effect.1.trans same)
    have policy := scan_source_policy pre pReached pFrame
    have facts : SizeSiteFacts .number LaserFragment.fn_934 scanMutable a entry p := by
      apply sizeSiteFacts_of_arguments .number policy
      refine ⟨Scan.numberSite.firstArgument,Scan.numberSite.lastArgument,Scan.numberSite.destination,
        Scan.numberSite.site,_,begin,next,pTodo,?_,?_,pNumber⟩
      · exact arguments (Scan.numberSite.firstArgument,u64 begin) (by simp)
      · exact arguments (Scan.numberSite.lastArgument,u64 next) (by simp)
    exact Or.inr ⟨rfl,p,pPath,facts⟩

#print axioms scan_number_checkpoint
end S4Shape.Callee
