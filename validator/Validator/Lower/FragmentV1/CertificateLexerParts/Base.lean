import Validator.Lower.FragmentV1.CertificateParts
import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1.CertificateLexerControl
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
/-!
[observed] Concrete B2 lowering chunks, checked against the independent
certificate recipes. Definitions shared by the serial per-function checks.
-- @ref LLP 0002.003#34-producers — each cached function output is checked by kernel conversion.
-/
namespace ConcreteCertificate

def item : Encode.Item → Certificate.Item
  | .label n => .label n
  | .instruction i => .instruction i
  | .branch link target => .branch link target
  | .branchCond c target => .branchCond c target
  | .compareBranch w nz r target => .compareBranch w nz r target
  | .adr r target => .adr r target

def node (n : Lower.FragmentV1Alloc.SymbolicNode) : Certificate.SymbolicNode :=
  ⟨n.function,n.path,n.source,n.startLabel,n.endLabel,n.returnLabel,n.breakLabel,n.continueLabel⟩
def call (c : Lower.FragmentV1Alloc.SymbolicCall) : Certificate.SymbolicCall :=
  ⟨c.caller,c.callee,c.path,c.returnLabel,c.continuation⟩
def state (s : Lower.FragmentV1Alloc.BuildState) : Certificate.BuildState :=
  ⟨s.items.map item,s.nodes.map node,s.calls.map call,s.fresh⟩

set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

end ConcreteCertificate
