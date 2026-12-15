# Appendix B. Designing a reusable category system

The examples below are modeling exercises, not claims about how every ontology must classify the same thing.

## B.1 Criteria for an ontology

Choose identity criteria before adding inheritance. A replacement battery receives a new serial number and can be transferred between pumps. A battery slot can persist as a position in a pump through several replacements. Keeping Battery and BatterySlot separate makes the inventory and maintenance questions answerable without equivocation. Test a proposed split by asking which changes preserve the identity of an instance.

## B.2 A starting partition for categories

Ask whether an entry describes a physical thing, abstract structure, or occurrence; then ask whether dependence or purpose has been folded into its name. A paper concert score is physical, the composition is abstract, and yesterday's performance is an occurrence. Burning the paper need not destroy the composition or undo the performance. These contrasting change tests help a team classify unfamiliar entries rather than choosing a category based on vocabulary alone.

## B.3 Roles and their participating relations

A person can act as a library borrower on Monday and not on Tuesday without changing their identity. Represent `BorrowerFor(person, library, time)` when the institution and interval matter. Derive a simpler borrower label for display rather than erasing the qualifying arguments from the source fact. Don't model the inverse relation as mere synonymy: if a library serves a borrower, it occupies the first position of a differently ordered predicate.

## B.4 Participant roles in events

In a package transfer, distinguish the actor, the transferred item, the source, the destination, and any tool. A cart carries the item but need not initiate the transfer. An event identifier lets distance, time, and participants attach to one event even when the same item makes repeated trips. Use explicit role edges when these facts must be queried together; a short binary predicate may suffice for a restricted query.

## B.5 Organizing role specializations

Give role names a general parent only when the corresponding implication is sound. A final handoff destination may qualify as an endpoint of a transfer, but a route waypoint does not necessarily qualify. Keep separate edges for subtype (handoff destination is a kind of endpoint role) and part-of (a handoff is part of a shipment). A query for endpoints should not accidentally return every waypoint just because waypoints occur in shipments.

## Questions and answers

**Can one entity be both actor and recipient?** Yes, unless the model forbids it. Participant labels classify positions in an event, not mutually exclusive person types.

**What test distinguishes an abstract work from its carrier?** Ask what remains when one carrier is destroyed or a second is made. Multiple carriers can realize the same work.
