# Cross-chapter review

## A name does not settle what it denotes

**Exercise.** Two records use the label “Pump 17.” One refers to an assembly, the other to the model used to order it. Should you merge them?

**Answer.** No. Preserve token and type as separate entities and assert the model relation only if a link is supported. See [ontology](02.md) and [sharing](07.md).

## Keep procedure and trace apart

**Exercise.** One kiln cycle aborts early and its recording ends before cooldown. Does this refute the normal cooldown procedure?

**Answer.** Not without a specification that says cooling must occur even after an abort. Separate required behavior, an actual run, and a lossy observation of it. See [processes](04.md).

## Separate truth from transport

**Exercise.** The repair bench imports a catalog’s serial-number facts. Should it treat catalog availability as shop availability?

**Answer.** No. An import bridge should name the intended propositions or vocabulary and the context in which they are valid. Availability can use a different local clock, reservation rule, or intended user. See [contexts](05.md).

## Ask for the right uncertainty

**Exercise.** A planner calls a device “almost ready,” and a recovered sensor says “ready” with 80% confidence. Are those degrees interchangeable?

**Answer.** No. The first can express graded membership in a vague category; the second can express uncertain evidence about a crisp claim. A separate missing entry may express ignorance rather than either type of degree. See [mixed knowledge](06.md).
