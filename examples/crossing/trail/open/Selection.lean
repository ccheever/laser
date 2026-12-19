-- @ref LLP 0049.017.011#checking-the-consumer-once
import Transport
namespace Trail.Feed.Charge
class Selection [Binding] where
  chosen : Handoff
abbrev handoff [Binding] [s : Selection] := s.chosen
abbrev delivery [Binding] [Selection] := handoff.exits
end Trail.Feed.Charge
