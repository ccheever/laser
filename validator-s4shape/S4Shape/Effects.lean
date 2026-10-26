import S4Shape.Local

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

def emitWrites (a : EntryInput) (c : Config) : Addr → Prop :=
  TokenRange a (localNat c "s@989.ntok") (if localNat c "s@989.nref" = 0 then 1 else 0)

def scanWritesFor (a : EntryInput) (c : Config) : Addr → Prop :=
  scanWrites a
    ⟨localNat c "s@1319.ntok", localNat c "s@1319.nref", localNat c "s@1319.depth",
      localNat c "s@1319.line", localNat c "s@1319.base", localNat c "s@1319.seen",
      localNat c "s@1319.first", localNat c "s@1319.second"⟩
    (localNat c "start@1300") (localNat c "end@1289")

end S4Shape
