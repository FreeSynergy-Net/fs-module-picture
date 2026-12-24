# Checklist: fs-module-picture

What is left to complete this repo (English; public, no internal notes). The module is a sheet: nothing here is Rust.

Standards behind it: schema.org `ImageObject` (the parent of the kind `Picture`); stored by the object host.

- [ ] Run the sheet through the object host (host 0.2.0 with create-with-blob): `ImageObject` resolves as the parent, the word set, `sees` on every read path, a foreign picture reads as unknown-object, delete is refused for a bot.
- [ ] Forms: `catalog/forms.json` still names the old fields (`kind`, `license`, `image`); rewrite it as descriptions of the new kind (the fields of the parents plus `creator` and `labels`), or drop it when the host derives forms from the sheet.
- [ ] German texts: `texts/de.mf2` is missing (the keys of `texts/en.mf2` must be the same); a helper translates.
- [ ] Tag gate: strip or ask before EXIF and XMP metadata (above all GPS) leave the store (export, share, publication); a photo's location is personal data.
- [ ] `ai_access` (default no) needs a sheet key; not enforced yet.
- [ ] Later kinds `Photograph` and `Painting` as children of `Picture`; they come with a sheet each, not with code.
- [ ] The capture claim (who started it, when) comes with MB-3: its facts are stamped by the host (door initiator, host clock), never taken from a caller's params.
- [ ] Samples: `samples.toml` moves to the host's shared shelf if the host offers one (like the movie samples); the four works stay data, CC0, no images.
- [ ] Release caller: the workflow builds a package without a service binary now; check `release.yml` for the sheet-only module (as `fs-module-weather`), and write the release row.
- [ ] `metainfo.xml` names the host package as a requirement once the host package is published (as `fs-module-weather` plans).
