import S4Shape.V2.ScanJoint.StringClose

-- @ref LLP 0002.003#115-for-ccheever — only the two finite escape-refusal branches remain after closing normal and break iterations.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def RefusalBodyReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task),
    Facts o f v pos → pos < o.finish → o.finish ≤ o.af.n →
    f.todo = .stmt ScanSplit.Quoted.quoteBody ::
      .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF →
    v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV →
    byteAt o.af f.state.mem pos = 92 →
    (pos+1 = o.finish ∨ ¬ AllowedEscape (byteAt o.af f.state.mem (pos+1))) →
    Nonempty (Iteration o f v pos tailF tailV)

theorem body_of_refusal (row : RefusalBodyReplay) : BodyReplay := by
  intro o f v pos tailF tailV facts inside bound todoF todoV
  by_cases quote : byteAt o.af f.state.mem pos = 34
  · exact close_iteration o f v pos tailF tailV facts inside bound todoF todoV quote
  · by_cases slash : byteAt o.af f.state.mem pos = 92
    · by_cases atEnd : pos+1 = o.finish
      · exact row o f v pos tailF tailV facts inside bound todoF todoV slash (Or.inl atEnd)
      · by_cases allowed : AllowedEscape (byteAt o.af f.state.mem (pos+1))
        · exact escape_iteration o f v pos tailF tailV facts (by omega) bound todoF todoV slash allowed
        · exact row o f v pos tailF tailV facts inside bound todoF todoV slash (Or.inr allowed)
    · exact plain_iteration o f v pos tailF tailV facts inside bound todoF todoV quote slash

#print axioms body_of_refusal
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
