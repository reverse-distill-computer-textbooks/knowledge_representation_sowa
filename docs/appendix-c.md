# Appendix C. Modeling and translating complete examples

A good example includes both positive consequences and cases that must remain undecided.

## C.1 Reservations as commitments with intervals

Model a reservation as its own record with a customer, requested room category, status, and half-open date interval. An assigned room is a separate link that may arrive later. With confirmed bookings on [June 10, June 12) and [June 12, June 14), assigning the same room is allowed by an overlap-only policy: checkout and check-in share a boundary without overlap. [June 11, June 13) would conflict with either confirmed booking. Under incomplete information, failure to derive a conflict does not guarantee availability; an operational booking service needs a complete inventory view and transactional enforcement.

## C.2 Work, copy, and loan in a catalog

Two copies may realize one edition of a work, while each active loan refers to one copy. If copy C7 is already on loan and C8 is on the shelf, a title-level reporting flag may say the work is available, but it cannot authorize lending C7 again. Build a test fixture with both copies and a third copy of a different translation. The expected query can keep availability at copy level while still grouping by work or edition. Identifiers, not matching titles, establish reference.

## C.3 Defining a controlled vocabulary

Attempto Controlled English (ACE) reduces ambiguity by restricting syntax and interpreting accepted constructions systematically. Maintain a vocabulary table that distinguishes nouns such as `sensor` and `relay`, transitive verbs such as `monitors`, and proper names such as `Bay1`. If `sensor` means a physical probe in one module and a data stream in another, resolve that conflict in the lexicon rather than trusting the controlled grammar to fix it. Use a controlled vocabulary when domain reviewers need to read sentences that will be translated into logic.

## C.4 Checking the logical translation of a controlled sentence

For the example “Every sensor monitors a relay,” the natural controlled reading is ∀x (Sensor(x) → ∃y (Relay(y) ∧ Monitors(x,y))). A translation might introduce event or discourse structures internally; the simple first-order formula states the intended truth conditions for this example. A two-sensor interpretation in which each monitors its own relay validates the universal reading and falsifies the claim that there is one relay monitored by both. Pair the test with an interpretation containing a sensor and no monitored relay, where the sentence is false. Translation QA must compare these meanings as well as syntax.

## Questions and answers

**Does recording a requested category reserve a particular room?** No. Commitments about capacity and assignments to physical rooms are distinct relations.

**If the parser accepts a policy sentence, is the policy safe to deploy?** Not yet. Use small examples and counterexamples to check scope, identities, and what the system assumes about facts that have not been recorded.
