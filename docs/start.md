# Start here

A representation makes some distinctions easy to preserve and others easy to lose. A shared equipment catalog, for example, can agree about the identity of a device without agreeing whether it counts as available in every context.

[Chapter index](../CHAPTERS.md) · [Author’s contents](https://www.jfsowa.com/krbook/krtoc.htm) · [Cross-chapter review](review.md)

![Two scoped stores with one explicit bridge](../diagrams/scoped-inference.svg)

## Contexts lab

Run scoped ground Horn inference with local closure and explicit imports. The same symbol can be present in one context and absent in another. [Python](../examples/python/contexts.py) · [Rust](../examples/rust/contexts.rs)

## Projection lab

Match an existential conjunction against ground graph facts while honoring repeated variables. A successful witness is evidence for that query, not a claim of arbitrary first-order inference. [Python](../examples/python/projection.py) · [Rust](../examples/rust/projection.rs)

[Run both labs](../labs/README.md). For scope, start with [chapter 5](05.md); for graphs, see [appendix A](appendix-a.md).
