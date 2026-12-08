# P48 state: demo video flow

Session 00eb704c, kind read
Cap 10.1 M tokens

## Work in hand
Read the demo video and write `docs\design\DEMO-VIDEO-FLOW.md`. Finished.

## Units
None (no helpers).

## Agent ids
None.

## Outputs
- `docs\design\DEMO-VIDEO-FLOW.md` (7 sections, ends with a DONE line).
- Work folder `C:\my-driver-work\demo-video\` (left in place): `ggml-small.bin`, `transcript-ur.srt`, frames `f\` `d\`, sheets `sheets\`, scene-change logs.

## Results
Video: 328.3 s, a recording of `prototype\showcase` (driver sketch phone + owner phone, 18 of its 19 scenes; the sign-up scene is not in it). 79 images read (9 contact sheets of a 2 s sample, 59 single frames, 7 dense sheets, 4 zoom frames). Speech: Urdu with English words, transcribed locally with the ffmpeg `whisper` filter and `ggml-small.bin` (language locked to Urdu); quality low, given raw with readings marked `[?]`. Pairing: owner shows a 4-digit code (10-minute countdown, block pattern, "New code"), a dot labelled "in person" travels to the driver, driver types it and taps "Join"; no failure shown.

## Meter
Not read (helper session, no meter tool).

## Next step
None for this session. The orchestrator reads the deliverable.
