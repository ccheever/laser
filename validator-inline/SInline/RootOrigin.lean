import SInline.RootRelation

-- @ref LLP 0002.003#118-s4-the-route — initialize the existing joint origin with a projected private frame, preserving its public contract.
namespace SInline.RootRelation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.RootMemory

 def entryShadow (d : Config) : Config :=
   {Projection.config S4Shape.V2.shapeRoot.locals.length d with todo := [.stmt S4Shape.V2.shapeRoot.body]}

 def origin (af av : EntryInput) (c d : Config) (pre : S4Shape.RootPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_935 inlineRoot (S4Shape.Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract inlineProgram av d.state.mem)
    (pools : S4Shape.Callee.PoolsReady inlineProgram av d) : S4Shape.V2.RootJoint.Origin :=
   ⟨af,av,c,entryShadow d,pre,pair_variant_todo (EntryProjection.root c d _ entries) _,same,
     RootPath.old_contract contract,pools,rfl⟩

 structure PairedPrefix (o : S4Shape.V2.RootJoint.Origin) (c d t u : Config) where
   frozen : S4Shape.Callee.Prefix lexerS3 o.af c t
   variant : S4Shape.Callee.Prefix inlineProgram o.av d u
   bytes : ByteEffect (rootWrites o.af) d.state u.state

 def PairedPrefix.trans (first : PairedPrefix o c d t u) (last : PairedPrefix o t u f v) : PairedPrefix o c d f v :=
   ⟨first.frozen.trans last.frozen,first.variant.trans last.variant,first.bytes.trans last.bytes⟩

 theorem protect (o : S4Shape.V2.RootJoint.Origin) (prefix_ : RootPath.Prefix (rootWrites o.af) d u)
    (authority : S4Shape.V2.RootJoint.Authority.Invariant inlineProgram o.av d) :
    Nonempty (S4Shape.Callee.Prefix inlineProgram o.av d u) ∧
      S4Shape.V2.RootJoint.Authority.Invariant inlineProgram o.av u := by
   have writes : ByteEffect (rootWrites o.av) d.state u.state := by
     rw [←S4Shape.V2.RootJoint.root_writes_same o.same]
     exact prefix_.bytes
   have contract : InputContract inlineProgram o.av o.variant.state.mem := by
     rw [Ident.Primitive.interface.contract,←S4Shape.V2.input_contract_eq]
     exact o.contract
   exact (RootPath.Prefix.mk prefix_.count prefix_.path writes).protected authority contract

#print axioms origin
end SInline.RootRelation
