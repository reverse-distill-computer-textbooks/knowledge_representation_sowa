# Appendix A. Three notations for logical commitments

Treat these notations as ways of making claims, not merely ways of drawing or serializing the same strings.

## A.1 Quantifiers, connectives, and scope

Use predicate notation when you need to audit dependencies. In a compact charging-station model, ∀x (Bike(x) → ∃s (Station(s) ∧ Assigned(x,s))) permits one station per bike. By contrast, ∃s (Station(s) ∧ ∀x (Bike(x) → Assigned(x,s))) demands a common station, and even demands its existence when no bike exists. Two bikes assigned separately to two stations, with no other assignment, are a countermodel to the second sentence but satisfy the first. Before moving a quantifier, sketch a small interpretation in which a legal choice could depend on the outer variable.

## A.2 Concept nodes and relation nodes

Sketch a shared witness before writing variables. To represent a parcel sent to a depot and weighed by a clerk, use a single parcel node incident on a sending relation and a weighing relation; the depot and clerk occupy different argument positions. With only existential quantification and conjunction, translate concept types to unary predicates and numbered relation links to ordered argument positions. Splitting the common parcel node gives two independent existential variables and weakens the claim: one parcel can be sent and a different one weighed. Use a graph first when identity across several relationships is the main modeling risk.

## A.3 An interchange syntax for assertions

A KIF-style encoding can write a classification rule as `(forall (?x) (=> (SolarMeter ?x) (Meter ?x)))`. The parenthesized form exposes scope but does not by itself settle what `Meter` denotes or ensure that the receiving tool implements the relevant logic. For an interchange test, supply a positive case (`SolarMeter m` should imply `Meter m`) and a negative control (`Meter n` need not imply `SolarMeter n`). Compare consequences after import, not merely whether parsing succeeds. This example uses a small first-order fragment rather than claiming support for all of KIF.

## Questions and answers

**May an importer replace two graph nodes with different variables by a disequality?** No. Two existential variables may name the same entity unless distinctness follows separately.

**Does one station per bike mean exactly one?** Not in A.1. The existential means at least one; changing the model to require uniqueness needs an additional constraint.


Try the [projection lab](start.md#projection-lab) to test repeated variable bindings.
