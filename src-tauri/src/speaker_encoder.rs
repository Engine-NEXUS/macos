//! Dedicated ONNX Speaker Verification Encoder (Kaldi 80-bin fbank + CMVN).
//!
//! Replaces openWakeWord's speaker-invariant 96-dim keyword embeddings with a
//! dedicated speaker-identity encoder (`3D-Speaker CAM++`, `WeSpeaker ResNet34`,
//! `ERes2Net`, etc. in ONNX format) when `speaker_model.onnx` is installed.
//!
//! Lazy-loaded only when Voice Lock is enabled or during enrollment, so idle
//! RAM overhead is zero when Voice Lock is off.

use std::f32::consts::PI;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub const SAMPLE_RATE: f32 = 16_000.0;
pub const FRAME_LEN: usize = 400; // 25 ms @ 16 kHz
pub const FRAME_SHIFT: usize = 160; // 10 ms @ 16 kHz
pub const FFT_SIZE: usize = 512;
pub const NUM_MEL_BINS: usize = 80;
const LOW_FREQ_HZ: f32 = 20.0;
const HIGH_FREQ_HZ: f32 = 7_600.0;
const PRE_EMPHASIS: f32 = 0.97;
const MIN_EMBEDDING_DIM: usize = 32;

/// Locate an installed dedicated speaker ONNX model and compute its provenance ID.
pub fn resolve_speaker_model(resource_dir: &Path) -> Option<(PathBuf, String)> {
    let candidates = [
        resource_dir.join("oww").join("speaker_model.onnx"),
        resource_dir.join("resources").join("oww").join("speaker_model.onnx"),
        resource_dir.join("speaker").join("speaker_model.onnx"),
        resource_dir.join("resources").join("speaker").join("speaker_model.onnx"),
        PathBuf::from("resources/oww/speaker_model.onnx"),
        PathBuf::from("resources/speaker/speaker_model.onnx"),
    ];
    for cand in candidates {
        if cand.is_file() {
            if let Ok(model_id) = model_id_for_path(&cand) {
                return Some((cand, model_id));
            }
        }
    }
    None
}

/// Content-addressed model identifier (`onnx-<sha256_prefix_12>`) so swapping
/// speaker weights automatically invalidates incompatible stored profiles.
pub fn model_id_for_path(path: &Path) -> anyhow::Result<String> {
    let bytes = std::fs::read(path)
        .map_err(|e| anyhow::anyhow!("Failed to read speaker model {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    let hex_prefix: String = digest[..6].iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("onnx-{hex_prefix}"))
}

/// L2-normalize an embedding vector in place, returning `None` if zero or non-finite.
pub fn l2_normalize(vec: &[f32]) -> Option<Vec<f32>> {
    if vec.is_empty() || vec.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let norm_sq: f64 = vec.iter().map(|&x| f64::from(x) * f64::from(x)).sum();
    let norm = norm_sq.sqrt();
    if !norm.is_finite() || norm <= 1e-12 {
        return None;
    }
    Some(vec.iter().map(|&x| (f64::from(x) / norm) as f32).collect())
}

#[inline]
fn hz_to_mel(hz: f32) -> f32 {
    1127.0 * (1.0 + hz / 700.0).ln()
}

/// Precomputed Kaldi-compatible 80-bin Mel filterbank + Povey window.
struct FbankTables {
    window: [f32; FRAME_LEN],
    filters: Vec<Vec<(usize, f32)>>,
}

impl FbankTables {
    fn new() -> Self {
        let mut window = [0.0f32; FRAME_LEN];
        let denom = (FRAME_LEN - 1) as f32;
        for (n, w) in window.iter_mut().enumerate() {
            let hann = 0.5 - 0.5 * (2.0 * PI * n as f32 / denom).cos();
            *w = hann.powf(0.85);
        }

        let num_fft_bins = FFT_SIZE / 2;
        let fft_bin_width = SAMPLE_RATE / FFT_SIZE as f32;
        let mel_low = hz_to_mel(LOW_FREQ_HZ);
        let mel_high = hz_to_mel(HIGH_FREQ_HZ);
        let mel_delta = (mel_high - mel_low) / (NUM_MEL_BINS + 1) as f32;

        let mut filters = Vec::with_capacity(NUM_MEL_BINS);
        for bin in 0..NUM_MEL_BINS {
            let left_mel = mel_low + bin as f32 * mel_delta;
            let center_mel = left_mel + mel_delta;
            let right_mel = center_mel + mel_delta;

            let mut sparse = Vec::new();
            for k in 0..num_fft_bins {
                let mel = hz_to_mel(k as f32 * fft_bin_width);
                let up = (mel - left_mel) / (center_mel - left_mel);
                let down = (right_mel - mel) / (right_mel - center_mel);
                let weight = up.min(down).max(0.0);
                if weight > 0.0 {
                    sparse.push((k, weight));
                }
            }
            filters.push(sparse);
        }

        Self { window, filters }
    }
}

/// In-place 512-point radix-2 Cooley-Tukey complex FFT.
fn fft_radix2_512(re: &mut [f32; FFT_SIZE], im: &mut [f32; FFT_SIZE]) {
    let mut j = 0usize;
    for i in 1..FFT_SIZE {
        let mut bit = FFT_SIZE >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= FFT_SIZE {
        let half = len / 2;
        let angle_step = -2.0 * PI / len as f32;
        for start in (0..FFT_SIZE).step_by(len) {
            for k in 0..half {
                let angle = angle_step * k as f32;
                let wr = angle.cos();
                let wi = angle.sin();
                let i1 = start + k;
                let i2 = i1 + half;
                let tr = wr * re[i2] - wi * im[i2];
                let ti = wr * im[i2] + wi * re[i2];
                re[i2] = re[i1] - tr;
                im[i2] = im[i1] - ti;
                re[i1] += tr;
                im[i1] += ti;
            }
        }
        len <<= 1;
    }
}

/// Compute Kaldi-compatible 80-bin log-mel filterbank features with per-utterance CMVN.
/// Returns `(num_frames, flat row-major T * 80)` for 16 kHz mono audio.
pub fn compute_kaldi_fbank_80(samples: &[f32]) -> Option<(usize, Vec<f32>)> {
    if samples.len() < FRAME_LEN || samples.iter().any(|s| !s.is_finite()) {
        return None;
    }
    static TABLES: once_cell::sync::Lazy<FbankTables> = once_cell::sync::Lazy::new(FbankTables::new);
    let tables = &*TABLES;

    let num_frames = (samples.len() - FRAME_LEN) / FRAME_SHIFT + 1;
    if num_frames == 0 {
        return None;
    }

    let mut out = vec![0.0f32; num_frames * NUM_MEL_BINS];
    let mut col_sum = [0.0f64; NUM_MEL_BINS];
    let mut re = [0.0f32; FFT_SIZE];
    let mut im = [0.0f32; FFT_SIZE];
    let mut frame_buf = [0.0f32; FRAME_LEN];

    for t in 0..num_frames {
        let start = t * FRAME_SHIFT;
        let raw = &samples[start..start + FRAME_LEN];

        // Kaldi remove-dc-offset + pre-emphasis + Povey window
        let mean = raw.iter().sum::<f32>() / FRAME_LEN as f32;
        for i in 0..FRAME_LEN {
            frame_buf[i] = raw[i] - mean;
        }
        let mut prev = frame_buf[0];
        frame_buf[0] -= PRE_EMPHASIS * prev;
        for i in 1..FRAME_LEN {
            let cur = frame_buf[i];
            frame_buf[i] = cur - PRE_EMPHASIS * prev;
            prev = cur;
        }

        re.fill(0.0);
        im.fill(0.0);
        for i in 0..FRAME_LEN {
            re[i] = frame_buf[i] * tables.window[i];
        }
        fft_radix2_512(&mut re, &mut im);

        let row = &mut out[t * NUM_MEL_BINS..(t + 1) * NUM_MEL_BINS];
        for (m, sparse) in tables.filters.iter().enumerate() {
            let mut energy = 0.0f32;
            for &(k, w) in sparse {
                let power = re[k] * re[k] + im[k] * im[k];
                energy += w * power;
            }
            let log_e = energy.max(1e-10).ln();
            row[m] = log_e;
            col_sum[m] += f64::from(log_e);
        }
    }

    // Per-utterance CMVN (subtract mean across time per mel bin)
    let inv_t = 1.0 / num_frames as f64;
    let col_mean: Vec<f32> = col_sum.iter().map(|&s| (s * inv_t) as f32).collect();
    for t in 0..num_frames {
        let row = &mut out[t * NUM_MEL_BINS..(t + 1) * NUM_MEL_BINS];
        for m in 0..NUM_MEL_BINS {
            row[m] -= col_mean[m];
        }
    }

    Some((num_frames, out))
}

/// Dedicated ONNX speaker embedding extractor (e.g., 3D-Speaker CAM++, WeSpeaker ResNet34, ERes2Net).
pub struct SpeakerEncoder {
    session: ort::session::Session,
    input_name: String,
    model_id: String,
}

impl SpeakerEncoder {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let model_id = model_id_for_path(path)?;
        let session = ort::session::Session::builder()
            .map_err(|e| anyhow::anyhow!("speaker encoder builder: {e}"))?
            .with_intra_threads(1)
            .map_err(|e| anyhow::anyhow!("speaker encoder threads: {e}"))?
            .commit_from_file(path)
            .map_err(|e| anyhow::anyhow!("speaker encoder load {}: {e}", path.display()))?;
        let input_name = session
            .inputs()
            .first()
            .map(|i| i.name().to_string())
            .unwrap_or_else(|| "feats".to_string());
        Ok(Self {
            session,
            input_name,
            model_id,
        })
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    /// Extract an L2-normalized speaker embedding from 16 kHz mono speech samples.
    pub fn extract_embedding(&mut self, samples: &[f32]) -> anyhow::Result<Vec<f32>> {
        use ort::value::Tensor;

        let (num_frames, feats) = compute_kaldi_fbank_80(samples)
            .ok_or_else(|| anyhow::anyhow!("Audio too short or invalid for speaker fbank"))?;
        let tensor = Tensor::<f32>::from_array(([1usize, num_frames, NUM_MEL_BINS], feats.into_boxed_slice()))
            .map_err(|e| anyhow::anyhow!("speaker encoder input tensor: {e}"))?;
        let outputs = self
            .session
            .run(ort::inputs![self.input_name.as_str() => tensor])
            .map_err(|e| anyhow::anyhow!("speaker encoder inference: {e}"))?;
        let (_, raw) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| anyhow::anyhow!("speaker encoder output extract: {e}"))?;
        if raw.len() < MIN_EMBEDDING_DIM {
            anyhow::bail!("Speaker encoder returned too few dimensions: {}", raw.len());
        }
        l2_normalize(raw).ok_or_else(|| anyhow::anyhow!("Speaker encoder produced zero or non-finite vector"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft_detects_1khz_tone_peak_bin() {
        let mut re = [0.0f32; FFT_SIZE];
        let mut im = [0.0f32; FFT_SIZE];
        // Bin 32 at 16 kHz / 512 = 1000 Hz
        for (i, sample) in re.iter_mut().enumerate() {
            *sample = (2.0 * PI * 1000.0 * i as f32 / SAMPLE_RATE).sin();
        }
        fft_radix2_512(&mut re, &mut im);
        let (peak_bin, _) = (0..FFT_SIZE / 2)
            .map(|k| (k, re[k] * re[k] + im[k] * im[k]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        assert_eq!(peak_bin, 32);
    }

    #[test]
    fn kaldi_fbank_shape_cmvn_and_finite() {
        let samples: Vec<f32> = (0..16_000)
            .map(|i| 0.2 * (2.0 * PI * 440.0 * i as f32 / SAMPLE_RATE).sin())
            .collect();
        let (frames, feats) = compute_kaldi_fbank_80(&samples).expect("valid fbank");
        assert_eq!(frames, (16_000 - FRAME_LEN) / FRAME_SHIFT + 1);
        assert_eq!(feats.len(), frames * NUM_MEL_BINS);
        assert!(feats.iter().all(|v| v.is_finite()));

        // CMVN: each bin mean across time must be ~0
        for bin in 0..NUM_MEL_BINS {
            let mean: f32 = (0..frames).map(|t| feats[t * NUM_MEL_BINS + bin]).sum::<f32>() / frames as f32;
            assert!(mean.abs() < 1e-4, "bin {bin} mean was {mean}");
        }
    }

    #[test]
    fn kaldi_fbank_rejects_short_or_nan_audio() {
        assert!(compute_kaldi_fbank_80(&[0.0; 100]).is_none());
        let mut bad = vec![0.1f32; 800];
        bad[10] = f32::NAN;
        assert!(compute_kaldi_fbank_80(&bad).is_none());
    }

    #[test]
    fn l2_normalize_enforces_unit_norm_and_rejects_zero() {
        assert!(l2_normalize(&[0.0, 0.0, 0.0]).is_none());
        assert!(l2_normalize(&[1.0, f32::NAN]).is_none());
        let norm = l2_normalize(&[3.0, 4.0]).unwrap();
        assert!((norm[0] - 0.6).abs() < 1e-5);
        assert!((norm[1] - 0.8).abs() < 1e-5);
    }
}
