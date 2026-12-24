# Changelog

Version = tag.

## Unreleased (0.1.0, minor = breaking)

Working version, only lightly tested, may change.

- Changed (breaking, conversion): the module is a SHEET only. `commands.toml` (the sheet, at the repo root) declares the kind `Picture` (extends `ImageObject`; fields `creator`, `labels`; the word `delete` is the person's act with a revision). All Rust is gone: the crates `fs-picture-module`, `fs-picture-store`, `fs-picture-service` and `fs-picture` are deleted, with no compatibility layer; `picture.create`, `picture.update`, `picture.list`, `picture.get`, `image.attach` and `image.remove` no longer exist (the host words replace them; the bytes are the `content` of the host).
- Removed: `catalog/forms.json` (it named fields the sheet does not declare; the forms come from the sheet, form_source_level 2) and the `semver.yml` check of the deleted crate. The release workflow is the sheet release of kind module with no binaries (as `fs-module-weather`); `.fs/release.toml` asks for the check and windows runs.
- Added: `samples.toml`, four sample works as data (source `picture.sample`, CC0), never seeded into a person's store.
- Honest limits: the sheet has not run through the host yet; the German texts are missing; no EXIF/XMP stripping yet (a tag gate); `ai_access` has no sheet key yet.

## 0.0.2 - 16.12.2026

This tag ships the module package (release caller, Windows x86_64).

Working version, only lightly tested, may change.

- What this package does NOT do yet: there is no files adapter, so `image.attach` answers `unavailable` (the null object answers for the files module) and the image of a work cannot be attached; the cards N1 to N4 are open (a backend failure is mapped to not-yet, one bad record is skipped in `list`, an owner query in `fs-objects`, a key cursor), and the module has had no full review yet.
- Module package pieces: the release caller (`release.yml`, kind module, name `picture`, service `fs-picture-service`, Windows x86_64 on), `metainfo.xml` and `catalog/settings.toml`. Written with the help of Claude Sonnet 5.5 (Anthropic).

## 0.0.1 - 15.12.2026

Working version, only lightly tested, may change.

- This tag publishes the library crates only; the program package of the service comes with the release caller (card, 0.0.2).
- Slice PI-1a: the interface crate `fs-picture-module` (names, `Picture`, `PictureKind` with `Photograph` and `Painting`, `ImageRecord`, `License` with `NoLicenseGiven`, the seam `StatByRef`, the port `Pictures`, the codes) with `todo!()` bodies and shape tests; repository set up (README, checklist, CI callers, workspace). Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice PI-1b: the bodies (one image per work, `Depiction` of `picture-2d`, `ImageRecord::from_entry` through the released media kit and the unit `By`, the sheets of `Photograph` and `Painting` extending `CreativeWork`), the texts (en, de), the conformance kit and its hostile rows. The license is the `LicenseName` of `fs-kernel-license` (spelled `license` everywhere; `NamedLicense`, `NoLicenseGiven`). Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice PI-1c: the crate `fs-picture-store` (the port `Pictures` over `fs-objects` 0.3: a work is an AS2 object of the context `picture` with an inline `ImageObject`, own works only, a foreign and a missing object answer alike, codes only), the port method `detach_image` (additive), the record form `content`, the store kit (`store_kit`, with the fake files seam), the catalog (`picture.list/get/create/update`, `image.attach/remove`, no delete) and its texts. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Slice PI-1d: the crate `fs-picture-service` (the module as a service behind the door, owner only: the forms `rows` and `single-record`, the commands `picture.list/get/create/update` and `image.attach/remove` over `ObjectPictures`, refusals as codes only, a foreign and a missing work answer alike). The files seam is `FilesNotConnected` until the storage contract can look a file up by its reference. Written with the help of Claude Sonnet 5.5 (Anthropic).
- Tag gate K1: the seam `StatByRef` answers `NoEntry::NotFound` or `NoEntry::Unavailable` (replaces the unit `NotFound`); files that cannot be asked (not connected, failing, no answer within `FilesWait`, default 5 s in `Limits`) are a not-yet that waits for the new code `files-unreachable` and reach the person as `unavailable`, never as `unknown-record` ("not there"). `FilesNotConnected` now answers unavailable; `FilesWithin` asks any seam within the wait; `FakeFiles` can be cut off; two store-kit rows and three service rows (failing, not connected, no answer in time). Written with the help of Claude Opus 5.5 (Anthropic).
