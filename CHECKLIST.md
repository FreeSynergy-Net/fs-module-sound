# Checklist: fs-module-sound

Idea: module-sound = the kind `Sound` (extends `AudioObject`, a sheet on the object layer, CUT-object-layer D5); not the UI theme sounds of fs-sounds-base.

- [x] 2026-12-22 MB-7: kind Sound and the medium sound (done: sheet `commands.toml`, generated `catalog/commands.json`, crate `fs-sound` carrying it (the crate and the generated catalog are gone since 0.2.0, S-12), texts `en`)
- [x] 2026-12-22 licence files like the sibling repos
- [ ] Test the sheet through the host (fs-kernel-object-host 0.2.0): `AudioObject` resolves as the parent, the word set, `sees` on every read path, delete refused for a bot; until then the parent is only written, not proven (CHANGELOG)
- [ ] A typed licence reference for every work and `creator` on CreativeWork: cards at fs-kernel-types (owner C2); until then the parent field `licence` stands and `creator` is declared here
- [ ] The target `Actor` of `creator` is a name only until the host knows it (as in the task module)

- [x] 2026-12-22 S-1c: sample works as a read-only sample set `sound.sample` (done: root `samples.toml` at the PACKAGE ROOT beside commands.toml (PLAN-host-sample-set: the host serves it as fixed=sound.sample; bytes would go in `samples/<file>`), four works, CC0, no audio bytes, never seeded; the frozen crate `fs-sound` is untouched; the host's shelf serves it, C5)
- [ ] S-2: crate `fs-sound-edit`: the edit list (regions in samples, gain envelope, style reference) and the `Medium` adapter, non-destructive; first operations `property.set(property.volume)` on a range, `selection.delete`, `style.apply`; no DSP, no decoder
- [ ] DSP (normalise and so on) as natives from the core crate `fs-core-audio` (no new `fs-lib-*`; wraps foreign crates such as ebur128 and rubato, never forks): later, when a command needs it
- [ ] Playback applies the edit list in fs-components-sound (decoder through an existing crate, pinned, in the component; not here)
- [ ] The program `fs-sound` stays a description over this module (MB-8): its forms must name the kind `Sound`

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. DJ board: beat and key detection and time stretch · beat, key and grid: candidate `stratum-dsp` (MIT OR Apache-2.0, pure Rust, quality unproven: a corpus test with known-BPM CC0 files decides), wrapped in `fs-core-audio`; GPL `aubio-rs` is refused by the licence gate; time stretch candidates `timestretch` (pure Rust) and `signalsmith-stretch` (C++ build), each needs a Windows check; playback through cpal and rodio
- [ ] 21.12. Licence files like sibling repos · Add licence files like the sibling repos
- [ ] 21.12. Music recording and podcast episode kinds · Sound works extend the creative-work kind; duration comes from the media object; the sound module is still a skeleton
- [ ] 21.12. Shared sounds for breaks · sound names for break start and end come from the shared sound set and play through the sound module
- [ ] 21.12. Sound module skeleton only · Module and program are skeletons; the audio code is not created yet: it will be the core crate `fs-core-audio`, wrapping foreign crates
- [ ] 21.12. Waveform and loudness · Loudness through the ebur128 crate; waveform peaks written by us
- [ ] 23.12. `texts/de.mf2` is a helper translation, not proofread (the packager needs en and de)
- [x] 23.12. S-12 (Fable review, user decision 23.12.): the crate `fs-sound` only wraps data and the catalog exists three times (`commands.toml`, `catalog/commands.json`, byte-equal `crates/fs-sound/data/commands.json`). No new crate of this kind is made; when the host reads the sheet itself (read_sheet) delete the crate, the committed generated JSON and the copy test, (the samples already sit at the sheet level); a sheet-only module has no code. After the plan-pin round of module data mode: convert (delete the crate and the committed JSON, sheet only) and give the lane advisor the head. The edit-list crate `fs-sound-edit` (S-2) is real code and stays, born with its final name. DONE in 0.2.0 (this head).
