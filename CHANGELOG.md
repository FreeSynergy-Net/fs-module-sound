# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the kind Sound as data (extends AudioObject). `commands.toml` is the sheet, `catalog/commands.json` is generated from it. The crate `fs-sound` only carries the catalog. No audio bytes, no DSP, no edit list yet.
- Honest limits: `ai_access` (default no) is not enforced yet (no sheet key).
