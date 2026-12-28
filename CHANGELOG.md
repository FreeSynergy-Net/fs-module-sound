# Changelog

Version = tag.

## Unreleased

- Changed (breaking, rename): the module and contract word is `sounds` (plural, user rule: object `sound`, module `sounds`); the kind key is `sound`; the metainfo id is `net.freesynergy.modules.Sounds`; no alias of the old word. The repository rename `fs-module-sound` to `fs-module-sounds` is the owner's GitHub step.

## 0.2.0

Working version, only lightly tested, may change.

- Breaking (written with AI help, Claude Sonnet 5.5): the module is a sheet module without code (module data mode). Removed: the carrier crate `fs-sound` (it held only the catalog text), `Cargo.toml`, `Cargo.lock`, `clippy.toml`, `.cargo/`, the generated `catalog/commands.json` and its byte-equal copy `crates/fs-sound/data/commands.json` with the copy test. `commands.toml` is the ONE source; the object host reads the sheet itself and the package is built from `commands.toml`, `samples.toml`, `texts/` and `metainfo.xml`. No consumer of the crate existed.
- Added: `metainfo.xml` (addon `net.freesynergy.modules.Sounds`), the sheet release caller (no binaries; the five permissions and the GPG secrets), CI callers pinned to the tool at f99a18f2.
- `host = ">= 0.4"`, `rights = "owner-only"` and `ai_access = "no"` on the kind `sounds` (the host refuses a sheet without a rights rule and never meets a missing key).
- Honest limits: the kit rows through the host wait until the host serves sheets of this shape (as in the task module).

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the kind Sound as data (extends AudioObject). `commands.toml` is the sheet, `catalog/commands.json` is generated from it. The crate `fs-sound` only carries the catalog. No audio bytes, no DSP, no edit list yet.
- Honest limits: `ai_access` (default no) is not enforced yet (no sheet key).
