# Checklist: fs-module-sound

Idea: module-sound = the kind SoundWork (a CreativeWork, medium sound; Opus/FLAC); not the UI theme sounds of fs-sounds-base.

These are the open items for this repo.

- [ ] MB-7: kind SoundWork and the medium sound - waits for MB-1 (trait review)
- [ ] licence files like the sibling repos

Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. DJ board: beat and key detection and time stretch · No beat (BPM) or key detection crate found; time stretch candidate signalsmith-stretch needs a Windows check; playback through cpal and rodio
- [ ] 21.12. Licence files like sibling repos · Add licence files like the sibling repos
- [ ] 21.12. Music recording and podcast episode kinds · Sound works extend the creative-work kind; duration comes from the media object; the sound module is still a skeleton
- [ ] 21.12. Shared sounds for breaks · sound names for break start and end come from the shared sound set and play through the sound module
- [ ] 21.12. Sound module skeleton only · Module and program are skeletons; the audio library is not created yet and will be an adapter around a craft audio crate
- [ ] 21.12. Waveform and loudness · Loudness through the ebur128 crate; waveform peaks written by us
- [ ] 21.12. Sound codecs through Opus and FLAC adapters · Use the craft-audio codecs (Opus, FLAC) through adapters; the soundcraft application is not used.
- [ ] 21.12. The repo has no CI workflow · pushes and branches run no check at all; add the shared check and Windows jobs before the first code lands
