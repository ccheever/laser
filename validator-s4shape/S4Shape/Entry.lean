import S4Shape.Local

-- @ref LLP 0002.003#118-s4-the-route — independently owned session-1 refinement row.
namespace S4Shape
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Lower.FragmentV1 Lower.FragmentV1Alloc

def EntryTransport : Prop :=
  ∀ av mv, InputContract shapeProgram av mv →
    ∃ af mf c d, RootPre af c ∧
      InputContract lexerS3 af mf ∧ entryStart lexerS3 af mf = .ok c ∧
      entryStart shapeProgram av mv = .ok d ∧
      c.state.mem = mf ∧ d.state.mem = mv ∧
      Nonempty (EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d) ∧
      FragmentV1Machine.SameCaller lexerS3 af av mf mv ∧ TablesReady av d

theorem entry_transport : EntryTransport := by sorry

end S4Shape
