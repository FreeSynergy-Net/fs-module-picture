# fs-module-picture

The module `picture`: what a person made or keeps as a still picture. It is a SHEET and nothing else (no Rust, no logic): `commands.toml` declares the kind `Picture`, which extends `ImageObject` of the object host, so a picture IS an image object with `content`. The bytes are the `content` of the host, never a field of this module. Sample works are data (`samples.toml`, source `picture.sample`) and are never seeded into a person's store. The words of the module are in `texts/`.

It does not hold bytes (the host stores them), editing steps, capture, galleries or license maths.

The open work is in [CHECKLIST.md](CHECKLIST.md).

Dual licensed `MIT OR Apache-2.0`. Written with the help of an AI assistant (Claude Sonnet 5.5, Anthropic); every change is reviewed before it lands.
