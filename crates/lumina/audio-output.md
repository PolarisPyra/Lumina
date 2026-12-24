# Sound output

Every game's audio engine plays through one output stream (`lumina-audio`), mixed as stereo floats at
48 kHz. Music comes from a bounded queue of decoded frames, and only frames the mixer consumes advance
the music clock. Sound effects play from preloaded samples and bypass that queue. The game decides when
a judgment or a chart cue sounds.

## Linux

Building needs pkg-config, a C compiler and the development headers of each backend. On Debian and
Ubuntu those are `libpipewire-0.3-dev` (0.3.50 or newer) and `libjack-jackd2-dev`. The build reports a
backend it leaves out because its headers are missing.

The client libraries load at runtime. Lumina first asks PipeWire for a 600-frame period. If the library
is missing or the stream cannot start, it connects to a running JACK server and exposes left and right
output ports, connected to the first two physical playback inputs when there are any; patch the ports by
hand for other routes. JACK controls the rate and the block size. If neither starts, the editor stays
usable without sound.

## Checking it

`cargo test -p lumina-audio` runs the offline tests.
`cargo run -p lumina-playback --example output_probe` runs the live backend, the playback clock, pause
and resume with a test file at zero gain. To see JACK take over on a machine with both servers, set
`PIPEWIRE_REMOTE` to a remote that does not exist for that run.

The probe reports the last callback size in frames and counts frames missing from the decode queue. The
graph delay is what the server reports. PipeWire also reports queued and resampler frames as a separate
duration. These values are not the end-to-end input latency, and Lumina applies no guessed offset.
