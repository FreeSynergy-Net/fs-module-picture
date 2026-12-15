# fs-module-picture

The module `picture`: what a person made or keeps as a still picture. It holds the works (`Photograph`, `Painting`) and their image records (`ImageObject`, tied to the work by a `Depiction` of the medium `picture-2d`). A work holds only the NAME of its image record, never bytes or a path. It does not hold the bytes (storage), editing steps, capture, galleries or license maths.

**State: slice PI-1a.** One crate, `fs-picture-module`: the names, the traits and the types, with `todo!()` bodies, for the trait review before any body is written. Nothing is released.

The `[patch]` block in the root `Cargo.toml` is development only (the 0.7.0 interfaces line is not in the registry yet) and goes before any release.

The open work is in [CHECKLIST.md](CHECKLIST.md).

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude Sonnet 5.5, Anthropic); every change is reviewed before it lands.
