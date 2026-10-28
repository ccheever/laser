import SInline.ScanProjection
import SInline.ScanCode

/-!
[inferred] A header wraps V2's original logical Header, retaining its source
invariant, rank and cursor. The added fields bind it to one actual inline
configuration and actual cumulative frame effect. Only the scan-local todo
is mapped; the enclosing continuation is unchanged.
-- @ref LLP 0002.003#118-s4-the-route — reuse the V2 scanner joint checkpoint with a private-home projection.
-/
namespace SInline.ScanRelation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress

 def shadow (entry actual : Config) (todo : List Task) : Config :=
   {PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual with todo}

 structure Header (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) where
   logical : S4Shape.V2.ScanProgress.Header o
   actual : Config
   projected : logical.variant = shadow entry actual (S4Shape.V2.ScanProgress.headTasks logical.previous (variantTail o))
   actualTodo : actual.todo = ScanCode.headTasks logical.previous (ScanCode.tail entry)
   live : LiveFrame inlineScan actual
   effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable

 structure PairedPath (o : S4Shape.V2.ScanProgress.Origin) (c d f v : Config) : Prop where
   frozen : S4Shape.V2.ScanProgress.Path lexerS3 o.af c f
   variant : S4Shape.V2.ScanProgress.Path inlineProgram o.av d v
   bytes : ByteEffect (scanWrites o.af o.initial o.start o.finish) d.state v.state

 theorem PairedPath.trans (first : PairedPath o c d f v) (last : PairedPath o f v t u) : PairedPath o c d t u :=
   ⟨first.frozen.trans last.frozen,first.variant.trans last.variant,first.bytes.trans last.bytes⟩

 theorem origins (af av : EntryInput) (c d : Config) (pre : S4Shape.ScanPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_934 inlineScan (S4Shape.Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract inlineProgram av d.state.mem)
    (pools : S4Shape.Callee.PoolsReady inlineProgram av d) :
    ∃ o : S4Shape.V2.ScanProgress.Origin, o.af = af ∧ o.av = av ∧ o.frozen = c ∧
      o.variant = Projection.config S4Shape.V2.shapeScan.locals.length d :=
   origin_of_entries pre (EntryProjection.scan c d _ entries) same (RootPath.old_contract contract) pools

#print axioms PairedPath.trans
#print axioms origins
end SInline.ScanRelation
