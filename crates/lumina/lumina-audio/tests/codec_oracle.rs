//! Native decoders compared with ffmpeg on generated vectors (skipped when ffmpeg is missing).

use lumina_audio::codec::{self, PcmSource};
use std::path::{Path, PathBuf};
use std::process::Command;

fn ffmpeg() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn directory() -> PathBuf {
    let d = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../target/test-scratch/codec");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Encodes a 3.3 s noisy sweep with `arguments` into `name`.
fn make(name: &str, ch: u32, rate: u32, arguments: &[&str]) -> PathBuf {
    let out = directory().join(name);
    let source = format!(
        "aevalsrc=0.6*sin(2*PI*(200+400*t)*t)+0.2*random(0)|0.5*sin(2*PI*660*t)*cos(3*t):s={rate}:d=3.3"
    );
    let state = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            &source,
            "-ac",
            &ch.to_string(),
        ])
        .args(arguments)
        .arg(&out)
        .status()
        .unwrap();
    assert!(state.success(), "ffmpeg encode {name}");
    out
}

fn reference(path: &Path) -> Vec<f32> {
    let o = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-f", "f32le", "-c:a", "pcm_f32le", "-"])
        .output()
        .unwrap();
    assert!(o.status.success());
    o.stdout
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| f32::from_le_bytes(b))
        .collect()
}

fn decode(source: &mut dyn PcmSource) -> Vec<f32> {
    let mut all = Vec::new();
    let mut buffer = vec![0.0; 4096 * source.channels()];
    loop {
        let n = source.read(&mut buffer);
        if n == 0 {
            break all;
        }
        all.extend_from_slice(&buffer[..n]);
    }
}

fn check(name: &str, ch: u32, rate: u32, arguments: &[&str], tolerance: f32) {
    let path = make(name, ch, rate, arguments);
    let want = reference(&path);
    let mut source = codec::open(std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(source.channels(), ch as usize, "{name} channels");
    assert_eq!(source.sample_rate(), rate, "{name} rate");
    let got = decode(source.as_mut());
    let difference = got
        .iter()
        .zip(&want)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0f32, f32::max);
    println!(
        "{name}: {} vs {} samples, max diff {difference:e}",
        got.len(),
        want.len()
    );
    assert_eq!(got.len(), want.len(), "{name} length");
    assert!(difference <= tolerance, "{name} max diff {difference}");
    if let Some(f) = source.frames() {
        assert_eq!(f as usize * ch as usize, want.len(), "{name} frames()");
    }
    let c = ch as usize;
    for at in [
        0usize,
        1,
        4095,
        4096,
        12345,
        want.len() / c / 2 + 7,
        want.len() / c - 3,
    ] {
        source.seek(at as u64).unwrap();
        let mut b = vec![0.0; 300 * c];
        let n = source.read(&mut b);
        let expect = &want[at * c..(at * c + 300 * c).min(want.len())];
        assert_eq!(n, expect.len(), "{name} seek {at} length");
        let d = b[..n]
            .iter()
            .zip(expect)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(d <= tolerance, "{name} seek {at} diff {d}");
    }
}

#[test]
fn wav_matches_ffmpeg() {
    if !ffmpeg() {
        return;
    }
    check("s16.wav", 2, 44100, &["-c:a", "pcm_s16le"], 0.0);
    check("u8.wav", 1, 22050, &["-c:a", "pcm_u8"], 0.0);
    check("s24.wav", 2, 48000, &["-c:a", "pcm_s24le"], 0.0);
    check("s32.wav", 2, 48000, &["-c:a", "pcm_s32le"], 0.0);
    check("f32.wav", 2, 48000, &["-c:a", "pcm_f32le"], 0.0);
    check("f64.wav", 1, 96000, &["-c:a", "pcm_f64le"], 0.0);
    check("alaw.wav", 1, 8000, &["-c:a", "pcm_alaw"], 0.0);
    check("mulaw.wav", 2, 8000, &["-c:a", "pcm_mulaw"], 0.0);
    check("ima.wav", 2, 44100, &["-c:a", "adpcm_ima_wav"], 0.0);
    check("ima1.wav", 1, 32000, &["-c:a", "adpcm_ima_wav"], 0.0);
    check("ms.wav", 2, 44100, &["-c:a", "adpcm_ms"], 0.0);
    check("ms1.wav", 1, 22050, &["-c:a", "adpcm_ms"], 0.0);
    check("ext.wav", 6, 48000, &["-c:a", "pcm_s16le"], 0.0);
    check(
        "rf64.wav",
        2,
        44100,
        &["-c:a", "pcm_s16le", "-rf64", "always"],
        0.0,
    );
}

#[test]
fn flac_matches_ffmpeg() {
    if !ffmpeg() {
        return;
    }
    check("16.flac", 2, 44100, &["-c:a", "flac"], 0.0);
    check(
        "24.flac",
        2,
        96000,
        &["-c:a", "flac", "-sample_fmt", "s32"],
        0.0,
    );
    check(
        "mono.flac",
        1,
        48000,
        &["-c:a", "flac", "-compression_level", "12"],
        0.0,
    );
    check(
        "fixed.flac",
        2,
        44100,
        &["-c:a", "flac", "-compression_level", "0"],
        0.0,
    );
    check("5.1.flac", 6, 48000, &["-c:a", "flac"], 0.0);
    check(
        "small.flac",
        2,
        44100,
        &[
            "-c:a",
            "flac",
            "-frame_size",
            "1152",
            "-lpc_type",
            "cholesky",
        ],
        0.0,
    );
    check(
        "id3.flac",
        2,
        44100,
        &["-c:a", "flac", "-write_id3v2", "1", "-f", "flac"],
        0.0,
    );
}

#[test]
fn vorbis_matches_ffmpeg() {
    if !ffmpeg() {
        return;
    }
    check(
        "q3.ogg",
        2,
        44100,
        &["-c:a", "libvorbis", "-q:a", "3"],
        1e-4,
    );
    check(
        "q0.ogg",
        1,
        48000,
        &["-c:a", "libvorbis", "-q:a", "0"],
        1e-4,
    );
    check(
        "q10.ogg",
        2,
        48000,
        &["-c:a", "libvorbis", "-q:a", "10"],
        1e-4,
    );
    check(
        "5.1.ogg",
        6,
        48000,
        &["-c:a", "libvorbis", "-q:a", "5"],
        1e-4,
    );
    check(
        "native.ogg",
        2,
        44100,
        &["-c:a", "vorbis", "-strict", "-2"],
        1e-4,
    );
}

#[test]
fn m4a_matches_ffmpeg() {
    if !ffmpeg() {
        return;
    }
    // PNS is off: it fills bands with random noise, which no two decoders share.
    check(
        "aac.m4a",
        2,
        44100,
        &["-c:a", "aac", "-b:a", "128k", "-aac_pns", "0"],
        1e-4,
    );
    check(
        "aac1.m4a",
        1,
        22050,
        &["-c:a", "aac", "-b:a", "48k", "-aac_pns", "0"],
        1e-4,
    );
    check(
        "aac51.m4a",
        6,
        48000,
        &["-c:a", "aac", "-b:a", "384k", "-aac_pns", "0"],
        1e-4,
    );
    check("alac.m4a", 2, 44100, &["-c:a", "alac"], 0.0);
    check(
        "alac24.m4a",
        2,
        96000,
        &["-c:a", "alac", "-sample_fmt", "s32p"],
        0.0,
    );
}

#[test]
fn mp3_matches_ffmpeg() {
    if !ffmpeg() {
        return;
    }
    // MPEG-1 CBR with an ID3v2 tag and LAME gapless info.
    check(
        "cbr.mp3",
        2,
        44100,
        &["-c:a", "libmp3lame", "-b:a", "128k", "-id3v2_version", "3"],
        1e-4,
    );
    // MPEG-1 joint-stereo VBR.
    check(
        "vbr.mp3",
        2,
        48000,
        &["-c:a", "libmp3lame", "-q:a", "2"],
        1e-4,
    );
    // MPEG-2 LSF mono and MPEG-2.5.
    check(
        "lsf.mp3",
        1,
        22050,
        &["-c:a", "libmp3lame", "-b:a", "48k"],
        1e-4,
    );
    check(
        "m25.mp3",
        1,
        8000,
        &["-c:a", "libmp3lame", "-b:a", "16k"],
        1e-4,
    );
    // Layer II: ffmpeg's default mp2 decoder is fixed point, so allow its 16-bit rounding.
    check("l2.mp2", 2, 48000, &["-c:a", "mp2", "-b:a", "256k"], 1e-4);
}

#[test]
fn corrupt_encoded_files_never_panic() {
    if !ffmpeg() {
        return;
    }
    let files = [
        make("fz.mp3", 2, 44100, &["-c:a", "libmp3lame", "-b:a", "96k"]),
        make("fz.mp2", 2, 48000, &["-c:a", "mp2"]),
        make("fz.ogg", 2, 44100, &["-c:a", "libvorbis", "-q:a", "2"]),
        make("fz.m4a", 2, 44100, &["-c:a", "aac", "-b:a", "96k"]),
        make("fz-alac.m4a", 1, 44100, &["-c:a", "alac"]),
        make("fz.flac", 2, 44100, &["-c:a", "flac"]),
    ];
    let mut seed = 0x9e37_79b9u32;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let mut buffer = vec![0.0; 8192 * 2];
    for path in &files {
        let fixture = std::fs::read(path).unwrap();
        for round in 0..120 {
            let mut data = fixture.clone();
            if round % 4 == 0 {
                data.truncate(random() as usize % data.len());
            }
            for _ in 0..(random() % 60) {
                let i = random() as usize % data.len().max(1);
                if let Some(b) = data.get_mut(i) {
                    *b = random() as u8;
                }
            }
            if let Ok(mut s) = codec::open(data) {
                while s.read(&mut buffer) > 0 {}
                let _ = s.seek(u64::from(random() % 200_000));
                let _ = s.read(&mut buffer);
            }
        }
    }
}

#[test]
fn corrupt_input_never_panics() {
    let mut seed = 0x1234_5678u32;
    let mut random = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let fixture =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-data/sine-1s.flac")).unwrap();
    let mut buffer = vec![0.0; 8192];
    for round in 0..300 {
        let mut data = fixture.clone();
        if round % 3 == 0 {
            data.truncate(random() as usize % data.len());
        }
        for _ in 0..(random() % 40) {
            let i = random() as usize % data.len().max(1);
            if let Some(b) = data.get_mut(i) {
                *b = random() as u8;
            }
        }
        if let Ok(mut s) = codec::open(data) {
            while s.read(&mut buffer) > 0 {}
            let _ = s.seek(u64::from(random() % 50_000));
            let _ = s.read(&mut buffer);
        }
    }
}
