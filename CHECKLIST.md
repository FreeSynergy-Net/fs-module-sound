# Checklist: fs-module-sound

Idea: module-sound = the kind `Sound` (extends `AudioObject`, a sheet on the object layer, CUT-object-layer D5); not the UI theme sounds of fs-sounds-base.

- [x] 2026-12-22 MB-7: kind Sound and the medium sound (done: sheet `commands.toml`, generated `catalog/commands.json`, crate `fs-sound` carrying it, texts `en`)
- [x] 2026-12-22 licence files like the sibling repos
- [ ] Test the sheet through the host (fs-kernel-object-host 0.2.0): `AudioObject` resolves as the parent, the word set, `sees` on every read path, delete refused for a bot; until then the parent is only written, not proven (CHANGELOG)
- [ ] A typed licence reference for every work and `creator` on CreativeWork: cards at fs-kernel-types (owner C2); until then the parent field `licence` stands and `creator` is declared here
- [ ] The target `Actor` of `creator` is a name only until the host knows it (as in the task module)
- [ ] `ai_access` (default no): needs a sheet key; not enforced yet
- [ ] German texts (`texts/de.mf2`): translation by a helper
- [ ] S-1c: sample works as a read-only sample set `sound.sample` (data only, never seeded, no audio bytes until the host's `content()` path is usable)
- [ ] S-2: crate `fs-sound-edit`: the edit list (regions in samples, gain envelope, style reference) and the `Medium` adapter, non-destructive; first operations `property.set(property.volume)` on a range, `selection.delete`, `style.apply`; no DSP, no decoder
- [ ] DSP (normalise and so on) as natives from the lib `fs-lib-audio-dsp` (craft-audio-dsp through an adapter): later, when a command needs it
- [ ] Playback applies the edit list in fs-components-sound (decoder through an existing crate, pinned, in the component; not here)
- [ ] The program `fs-sound` stays a description over this module (MB-8): its forms must name the kind `Sound`

Prepared with the help of an AI assistant (Claude).
