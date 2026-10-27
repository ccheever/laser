import S6.Helpers.Calls
import S6.Helpers.Frame
import S6.TemplateEntryJoint

-- @ref LLP 0002.003.001#8-the-s6-pilot — retain arbitrary unrelated source loans throughout template replay.
namespace S6.Pilot.ScopeTemplate
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Simple

def loanNames : List String := ["b","toks","start","limit","scratch","frames","i","c","depth"]

class ClearLoans (loans : List String) : Prop where
  clear : ∀ name ∈ loanNames, loans.contains name = false

class LoanFree (loans : List String) (name : String) : Prop where
  clear : loans.contains name = false

instance {loans : List String} [ClearLoans loans] : LoanFree loans "b" :=
  ⟨ClearLoans.clear "b" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "toks" :=
  ⟨ClearLoans.clear "toks" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "start" :=
  ⟨ClearLoans.clear "start" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "limit" :=
  ⟨ClearLoans.clear "limit" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "scratch" :=
  ⟨ClearLoans.clear "scratch" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "frames" :=
  ⟨ClearLoans.clear "frames" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "i" :=
  ⟨ClearLoans.clear "i" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "c" :=
  ⟨ClearLoans.clear "c" (by simp [loanNames])⟩

instance {loans : List String} [ClearLoans loans] : LoanFree loans "depth" :=
  ⟨ClearLoans.clear "depth" (by simp [loanNames])⟩

end S6.Pilot.ScopeTemplate
