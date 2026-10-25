import Validator.Lower.FragmentV1.CertificateTests

/-!
[observed] A small validated IR program exits its outer loop from the inner
loop's preparation. B2's current recipe instead targets the inner break label.
The certificate therefore rejects escaping preparation exits syntactically;
the concrete lexer is independently checked to satisfy that restriction.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preparation retains its surrounding loop scope.
-/
namespace Validator.Lower.FragmentV1.PrepExitObstruction
open Showcase.FragmentV1 Certificate
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000

def annotation (name : Name) : LoopAnn := {
  name, invariants := [⟨.lit (.bool true), {}⟩], rank := .lit (.bits .w64 0), site := {} }

def body : Stmt := .seq
  (.while .skip (.lit (.bool true)) (annotation "outer")
    (.while .breakLoop (.lit (.bool false)) (annotation "inner") .skip))
  (.ret [.lit (.bits .w64 0), .lit (.bits .w64 0), .lit (.bits .w64 0)])

def program : Program := {Tests.program with functions := [{Tests.fn with body}]}

theorem validated : program.validate = .ok () := by rfl

def input : EntryInput := ⟨0,4096,8192,12288,65536,0,1,[],131072,4096⟩

def initial : Config :=
  match start program "root" [("n",.bits .w64 0),("cap",.bits .w64 1)]
      (entryBuffers program input) (fun _ => 0) (entryInitialized program input) with
  | .ok c => c
  | .error _ => ⟨⟨fun _ => none,0,fun _ => 0,fun _ => false,[]⟩, ⟨"bad",[],[],[]⟩,[],[]⟩

theorem returned_outer : (run program 32 initial).outcome =
    .returned [.bits .w64 0,.bits .w64 0,.bits .w64 0] := by decide +kernel

def spec : Resolved :=
  match expected program Tests.allocation [] with
  | .ok r => r
  | .error _ => ⟨[],[],[]⟩

def nodeAt (path : List Nat) : NodeBoundary :=
  (spec.nodes.find? (fun node => decide (node.path = path))).getD
    ⟨"missing",[],.endFunction,⟨0,0,0,0,0⟩⟩

theorem emitted_inner_break :
    (nodeAt [0,3,1]).code.breakByte = (nodeAt [0,3,5]).code.startByte ∧
    (nodeAt [0,3,1]).code.breakByte ≠ (nodeAt [0,5]).code.startByte := by decide +kernel

theorem rejected_preparation : loopPreparationsSupported body = false := by decide +kernel

#print axioms validated
#print axioms returned_outer
#print axioms emitted_inner_break
end Validator.Lower.FragmentV1.PrepExitObstruction
