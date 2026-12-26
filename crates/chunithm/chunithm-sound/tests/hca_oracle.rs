//! Compares the native HCA decoder with ffmpeg's on real CHUNITHM streams.
//! Needs `CHUNITHM_DATA_DIR` (the `App/data` folder) and `ffmpeg`; skipped otherwise.

use chunithm_sound::hca::{CHUNITHM_KEY, FRAME_SAMPLES, HcaDecoder, HcaHeader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Returns `(subkey, streams)` of an AFS2 archive.
fn afs2(bytes: &[u8]) -> (u16, Vec<&[u8]>) {
    assert_eq!(&bytes[..4], b"AFS2");
    let offset_size = usize::from(bytes[5]);
    let id_size = usize::from(bytes[6]);
    let count = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    let align = usize::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    let subkey = u16::from_le_bytes([bytes[14], bytes[15]]);
    let offset_position = 16 + count * id_size;
    let read = |i: usize| {
        let p = offset_position + i * offset_size;
        let mut v = 0usize;
        for k in 0..offset_size {
            v |= usize::from(bytes[p + k]) << (8 * k);
        }
        v
    };
    let streams = (0..count)
        .map(|i| &bytes[read(i).div_ceil(align) * align..read(i + 1)])
        .collect();
    (subkey, streams)
}

fn ffmpeg_decode(hca: &[u8], subkey: u16) -> Vec<f32> {
    use std::io::{Read, Write};
    let mut child = Command::new("ffmpeg")
        .args(["-v", "error", "-hca_lowkey"])
        .arg((CHUNITHM_KEY & 0xffff_ffff).to_string())
        .arg("-hca_highkey")
        .arg((CHUNITHM_KEY >> 32).to_string())
        .arg("-hca_subkey")
        .arg(subkey.to_string())
        .args(["-f", "hca", "-i", "pipe:0", "-f", "f32le", "pipe:1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("ffmpeg");
    let mut stdin = child.stdin.take().unwrap();
    let owned = hca.to_vec();
    let w = std::thread::spawn(move || stdin.write_all(&owned));
    let mut out = Vec::new();
    child.stdout.take().unwrap().read_to_end(&mut out).unwrap();
    let _ = w.join();
    child.wait().unwrap();
    out.as_chunks::<4>()
        .0
        .iter()
        .map(|&b| f32::from_le_bytes(b))
        .collect()
}

fn native_decode(hca: &[u8], subkey: u16) -> (HcaHeader, Vec<f32>) {
    let mut decoder = HcaDecoder::new(hca, CHUNITHM_KEY, subkey).expect("header");
    // ffmpeg negates the secondary channel in intensity bands; the game does not.
    decoder.use_ffmpeg_intensity_sign();
    let h = decoder.header().clone();
    let mut out = vec![0f32; h.frame_count as usize * FRAME_SAMPLES * h.channels];
    for f in 0..h.frame_count as usize {
        let at = h.header_size + f * h.frame_size;
        decoder.decode_frame(
            &hca[at..at + h.frame_size],
            &mut out[f * FRAME_SAMPLES * h.channels..][..FRAME_SAMPLES * h.channels],
        )
        .unwrap_or_else(|e| panic!("frame {f}: {e}"));
    }
    (h, out)
}

#[test]
fn native_hca_matches_ffmpeg() {
    let Some(root) = std::env::var_os("CHUNITHM_DATA_DIR").map(PathBuf::from) else {
        return;
    };
    if Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .status()
        .is_err()
    {
        return;
    }
    for (file, picks) in [
        ("A000/cueFile/cueFile000003/music0003.awb", &[0usize][..]),
        (
            "A000/cueFile/cueFile010001/systemvoice0001.awb",
            &[0, 5, 40][..],
        ),
        ("sound/chu.awb", &[0, 1, 2][..]),
    ] {
        let bytes = std::fs::read(root.join(file)).unwrap();
        let (subkey, streams) = afs2(&bytes);
        for &i in picks {
            let Some(hca) = streams.get(i) else { continue };
            let (h, ours) = native_decode(hca, subkey);
            let theirs = ffmpeg_decode(hca, subkey);
            let n = ours.len().min(theirs.len());
            assert!(
                n > 0 && theirs.len() + h.channels * FRAME_SAMPLES >= ours.len(),
                "{file}#{i}: lengths {} vs {}",
                ours.len(),
                theirs.len()
            );
            let mut max = 0f32;
            let mut at = 0;
            for k in 0..n {
                let d = (ours[k] - theirs[k]).abs();
                if d > max {
                    max = d;
                    at = k;
                }
            }
            let peak = theirs.iter().fold(0f32, |m, v| m.max(v.abs()));
            println!(
                "{file}#{i}: ch {} frames {} samples {n} peak {peak} max diff {max} at {at}",
                h.channels, h.frame_count
            );
            assert!(
                max < 1e-5,
                "{file}#{i}: max diff {max} at sample {at} (ours {} theirs {})",
                ours[at],
                theirs[at]
            );
        }
    }
}
