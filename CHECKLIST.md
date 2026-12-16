# Checklist: fs-module-picture

Standards behind it: schema.org `Photograph`, `Painting` (extending `CreativeWork`) and `ImageObject`; stored as ActivityStreams 2.

- [ ] PI-1a: the interface commit (traits and types, `todo!()` bodies) is reviewed by an Opus trait review before any body is written.
- [x] PI-1b (15.12.2026, branch unreviewed/pi1b-bodies): bodies, texts and the kit (hostile rows: wrong media type, size and pixel units, a work without an image, two owners with the same bytes are two objects, a license that refuses `Distribute` is recorded here, never enforced).
- [x] PI-1c (15.12.2026, branch unreviewed/pi1c-store): the store on fs-objects 0.3 and the catalog (picture.create/get/list/update, image.attach/remove; no delete in slice 1). Full review before a tag (own pictures only, NotFound alike for foreign, no existence oracle, codes only in refusals, no file name or path in an error).
- [x] PI-1d (15.12.2026, branch unreviewed/pi1d-service): the service on the module kit (crate `fs-picture-service`: owner only behind the door, picture.list/get/create/update and image.attach/remove, forms rows and single-record, privacy scenarios). The files seam is `FilesNotConnected` (every attach answers unknown-record) until the real adapter exists (card below). Full review before a tag.
- [ ] Release caller (`.github/workflows/release.yml`, Windows build and smoke test), `metainfo.xml`, `catalog/settings.toml`: the module package (0.0.2 card; written 2026-12-16 on branch `unreviewed/release-caller-002`, tick when landed and the first release run is green)
- [ ] The private seam `StatByRef` (one method, `stat_by_ref(&FileRef)`) is a temporary mirror of an additive method of `fs-kernel-storage`; delete it and use the storage contract when the method lands (card at fs-kernel-interfaces: `stat_by_ref` with NotFound alike for foreign and missing, and a publishable storage crate; today it is a git dependency only).
- [ ] Width and height of an image stay optional in `ImageRecord` until a format reading exists (they are not storage facts); then they are read once at attach time, never typed by a caller.
- [ ] Privacy at galleries and export: strip or ask before EXIF and XMP metadata (location, device, time) leave the person's own store; there is no stripping in our repos yet.
- [ ] License: `fs-kernel-license` parses and decides at share time (`may(Distribute)`); this module only keeps the license name, a missing one is recorded as `NoLicenseGiven`, never a default open license.
- [ ] The module `files` lacks two commands: store bytes and return a reference, and the facts of a stored file (cards are filed at fs-module-files).
- [ ] The `FileRef` carries a SHA-256, the files backend hashes with blake3: resolve before PI-1d (the store takes the reference as the seam gives it); not resolved in PI-1d, the service takes `file.sha256` as 64 hex digits as the contract says.
- [ ] Floor: `fs-kernel-types` 0.1.13 (the media kits and `Depiction` first exist there).
- [ ] `Import` as an object trait (a strategy per source, first a stored object, later capture): not needed in slice 1 (`attach_image` is the one way in); decide when the capture module writes pictures.
- [x] Remove the `[patch]` block and take registry versions before any tag (2026-12-15; service pins fs-rpc, fs-kernel-rights, fs-kernel-service-shell 0.7.0, rust-version 1.95).
- [ ] The catalog `requires` the module `files` at 0.7.0 (a guess until the files module names its version); check when it is tagged.
- [ ] A store query by owner (the object model has none): the store reads the context `picture` and filters by owner; replace with an owner query when `fs-objects` has one.

Prepared with the help of an AI assistant (Claude).
- [ ] The real files seam: `fs-kernel-storage` has `stat(&EntryId)` only and a `FileRef` is content addressed, so no adapter over released `StorageProvider` can answer `stat_by_ref` today. Until the method lands, `fs-picture-service` serves `FilesNotConnected` (inside `FilesWithin`) and `image.attach` answers `unavailable`. When the adapter is built, add a store-kit row for N1 and wire it in `build`.
- [ ] N1 (advisor): the `StatByRef` seam has only `NotFound`, so a failure of the files backend reads as an unknown object; the real storage port must map a backend failure to `NotYet` (the service then says `unavailable`). Add a kit row when the adapter is done.
- [ ] N2 (advisor): one bad own record fails the whole page of `list`; skip it and mark it (a damaged record must not hide the others).
- [ ] N3 (advisor): `fs-objects` needs an owner query; `list` reads all works of the context and filters by owner.
- [ ] N4 (advisor): the position cursor of `list` must become a key cursor as soon as delete exists (a delete between two pages shifts the positions).
- [ ] Service: `limits` (page size) ships as a default in code; it moves to a settings profile when the settings module is usable. No change feed and no taking back yet (comes with the trash over the activity log).
- [x] TAG GATE K1 (advisor, PI-1d; 2026-12-15, branch unreviewed/k1-unavailable): no picture tag before either the real files adapter is in, or `StatByRef` gets a second outcome `Unavailable`, so the null object answers `unavailable` and not "your file is not there" (this also fixes N1). The license and storage crates are pinned from the registry (0.7.1).
- [ ] Owner (advisor, interfaces 0.7.1 review): with the real files adapter, a picture's `ImageRecord` and owner are NEVER taken from `StorageFacts.owner` (the owner of the entry found, possibly someone else's shared copy of the same bytes). The owner always comes from the caller's context at the door; `stat_by_ref` only proves the file is there and visible, and gives size and media type. Kit row: attaching a file seen through someone else's share gives a record owned by the caller.
- [ ] Kind names (advisor, PI-1d): the re-spelling in `kind_of` belongs in the case-free registry, and it breaks for a two-word kind.
- [ ] `page.may` offers create without asking the rules (fine while only the owner gets through); ask the rules once seats come.
- [ ] FULL review and mutation tests of fs-module-picture (owner-only rights, no existence oracle, files seam, EXIF privacy) before V1.
