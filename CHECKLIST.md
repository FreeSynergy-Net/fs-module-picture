# Checklist: fs-module-picture

What is left to complete this repo (English; public, no internal notes). The module is a sheet: nothing here is Rust.

Standards behind it: schema.org `ImageObject` (the parent of the kind `Picture`); stored by the object host.

- [ ] Run the sheet through the object host (host 0.2.0 with create-with-blob): `ImageObject` resolves as the parent, the word set, `sees` on every read path, a foreign picture reads as unknown-object, delete is refused for a bot.
- [ ] Pins: `check.yml` and `windows.yml` pin the tool at 75d96558; move them to the current tool pin (as `fs-module-weather`).
- [ ] German texts: `texts/de.mf2` is missing (the keys of `texts/en.mf2` must be the same); a helper translates.
- [ ] Tag gate: strip or ask before EXIF and XMP metadata (above all GPS) leave the store (export, share, publication); a photo's location is personal data.
- [ ] `ai_access` (default no) needs a sheet key; not enforced yet.
- [ ] Later kinds `Photograph` and `Painting` as children of `Picture`; they come with a sheet each, not with code.
- [ ] The capture claim (who started it, when) comes with MB-3: its facts are stamped by the host (door initiator, host clock), never taken from a caller's params.
- [ ] Samples: `samples.toml` moves to the host's shared shelf if the host offers one (like the movie samples); the four works stay data, CC0, no images.
- [ ] Release caller: the workflow builds a package without a service binary now; check `release.yml` for the sheet-only module (as `fs-module-weather`), and write the release row.
- [ ] `metainfo.xml` names the host package as a requirement once the host package is published (as `fs-module-weather` plans).
- [ ] Image filter and guard (design reviewed 24.12.2026; replaces the earlier allow-list card): the formats give the FILTER, this module gives the GUARD. (1) A format package publishes its filter as signed data in its package description (the media types it reads, magic bytes, its own size and depth bounds; it never widens anything) and a bounded byte probe as code (magic signature and a header check, at most the first N bytes, never a full decode). (2) The guard of this module (family `fs-operators-guard-formats`) composes: allowed = the union of the installed formats' declared types AND-ed with this module's binding (images, its size cap); it may only tighten. (3) The host checks at create-with-blob by the magic bytes of the probe, never the declared type; the size bound is the smaller of the two; a type no installed format claims is refused (no formats, no allow); the host records which format claimed the content. (4) Full decoding of hostile input happens only where the bytes are shown or converted, under that format's limits. Kit rows: a PNG labelled image/jpeg is classified by the probe; unclaimed bytes are refused; an over-size blob is refused before storing; with no format installed every create-with-blob is refused; a guard narrower than the filter refuses a type the filter would allow. The guard is an operator of the door's guard step (fs-operators-guard-formats), so it is AND-ed there too and not only inside the host. The formats publish their filter in their signed package description; `fs-lib-formats` defines only the SHAPE. The same card stands in the CHECKLIST of fs-lib-formats and the host.
- [ ] A capture's licence is "own work" unless the person states otherwise (test T2): shown on the picture page, never decided by the capture program.
