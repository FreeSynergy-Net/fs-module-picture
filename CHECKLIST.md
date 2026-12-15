# Checklist: fs-module-picture

Standards behind it: schema.org `Photograph`, `Painting` (extending `CreativeWork`) and `ImageObject`; stored as ActivityStreams 2.

- [ ] PI-1a: the interface commit (traits and types, `todo!()` bodies) is reviewed by an Opus trait review before any body is written.
- [x] PI-1b (15.12.2026, branch unreviewed/pi1b-bodies): bodies, texts and the kit (hostile rows: wrong media type, size and pixel units, a work without an image, two owners with the same bytes are two objects, a license that refuses `Distribute` is recorded here, never enforced).
- [x] PI-1c (15.12.2026, branch unreviewed/pi1c-store): the store on fs-objects 0.3 and the catalog (picture.create/get/list/update, image.attach/remove; no delete in slice 1). Full review before a tag (own pictures only, NotFound alike for foreign, no existence oracle, codes only in refusals, no file name or path in an error).
- [ ] PI-1d: the service on the module kit. Full review before a tag.
- [ ] The private seam `StatByRef` (one method, `stat_by_ref(&FileRef)`) is a temporary mirror of an additive method of `fs-kernel-storage`; delete it and use the storage contract when the method lands (card at fs-kernel-interfaces: `stat_by_ref` with NotFound alike for foreign and missing, and a publishable storage crate; today it is a git dependency only).
- [ ] Width and height of an image stay optional in `ImageRecord` until a format reading exists (they are not storage facts); then they are read once at attach time, never typed by a caller.
- [ ] Privacy at galleries and export: strip or ask before EXIF and XMP metadata (location, device, time) leave the person's own store; there is no stripping in our repos yet.
- [ ] License: `fs-kernel-license` parses and decides at share time (`may(Distribute)`); this module only keeps the license name, a missing one is recorded as `NoLicenseGiven`, never a default open license.
- [ ] The module `files` lacks two commands: store bytes and return a reference, and the facts of a stored file (cards are filed at fs-module-files).
- [ ] The `FileRef` carries a SHA-256, the files backend hashes with blake3: resolve before PI-1d (the store takes the reference as the seam gives it).
- [ ] Floor: `fs-kernel-types` 0.1.13 (the media kits and `Depiction` first exist there).
- [ ] `Import` as an object trait (a strategy per source, first a stored object, later capture): not needed in slice 1 (`attach_image` is the one way in); decide when the capture module writes pictures.
- [ ] Remove the `[patch]` block and take registry versions before any tag.
- [ ] The catalog `requires` the module `files` at 0.7.0 (a guess until the files module names its version); check when it is tagged.
- [ ] A store query by owner (the object model has none): the store reads the context `picture` and filters by owner; replace with an owner query when `fs-objects` has one.

Prepared with the help of an AI assistant (Claude).
