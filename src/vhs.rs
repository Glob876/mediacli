use crate::{
    config::{self, boolean, number, string},
    media,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    f32::consts::PI,
    fs::File,
    io::{BufWriter, Read, Write},
    path::Path,
    process::{Command, Stdio},
};

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }
    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    #[inline]
    fn f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) * (1.0 / 16_777_216.0)
    }
    #[inline]
    fn uniform(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f32()
    }
    #[inline]
    fn usize_range(&mut self, lo: usize, hi: usize) -> usize {
        if hi <= lo {
            lo
        } else {
            lo + (self.next_u64() as usize % (hi - lo))
        }
    }
    /// Fast approximate standard normal N(0, 1) using sum of 3 uniforms (Irwin-Hall).
    #[inline]
    fn normal(&mut self, std_dev: f32) -> f32 {
        let s = self.f32() + self.f32() + self.f32() - 1.5;
        s * 2.0 * std_dev
    }
}

#[derive(Clone, Copy)]
struct GlitchWindow {
    start_frame: usize,
    len: usize,
    y_center: f32,
}

fn schedule_glitches(
    num_frames: usize,
    fps: f64,
    height: usize,
    rng: &mut Rng,
) -> Vec<GlitchWindow> {
    let mut windows = Vec::new();
    let step = ((fps * 1.9).round() as usize).max(24);
    let mut frame = ((fps * 0.9).round() as usize).max(12);
    while frame + 10 < num_frames {
        let len = rng.usize_range(7, 11);
        let y_center = rng.uniform(height as f32 * 0.2, height as f32 * 0.72);
        windows.push(GlitchWindow {
            start_frame: frame,
            len,
            y_center,
        });
        frame += step + rng.usize_range(0, (fps * 0.45).round() as usize + 1);
    }
    windows
}

fn horizontal_box_blur(
    src: &[f32],
    dst: &mut [f32],
    prefix: &mut [f64],
    w: usize,
    h: usize,
    radius: usize,
) {
    let win = (2 * radius + 1) as f64;
    for y in 0..h {
        let row = &src[y * w..(y + 1) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        let left = row[0] as f64;
        let right = row[w - 1] as f64;
        prefix[0] = 0.0;
        let mut acc = 0.0;
        for i in 0..radius {
            acc += left;
            prefix[i + 1] = acc;
        }
        for (i, &val) in row.iter().enumerate() {
            acc += val as f64;
            prefix[radius + i + 1] = acc;
        }
        for i in 0..radius {
            acc += right;
            prefix[radius + w + i + 1] = acc;
        }
        for x in 0..w {
            out[x] = ((prefix[x + 2 * radius + 1] - prefix[x]) / win) as f32;
        }
    }
}

fn soft_blur_rgb(src: &[u8], dst: &mut [f32], tmp: &mut [f32], w: usize, h: usize) {
    // Separable [0.2, 0.6, 0.2] blur for authentic subtle analog VHS softness.
    for y in 0..h {
        let row_off = y * w * 3;
        for x in 0..w {
            let xl = x.saturating_sub(1);
            let xr = (x + 1).min(w - 1);
            let il = row_off + xl * 3;
            let ic = row_off + x * 3;
            let ir = row_off + xr * 3;
            for c in 0..3 {
                tmp[ic + c] =
                    0.2 * src[il + c] as f32 + 0.6 * src[ic + c] as f32 + 0.2 * src[ir + c] as f32;
            }
        }
    }
    for y in 0..h {
        let yu = y.saturating_sub(1);
        let yd = (y + 1).min(h - 1);
        for x in 0..w {
            let iu = (yu * w + x) * 3;
            let ic = (y * w + x) * 3;
            let id = (yd * w + x) * 3;
            for c in 0..3 {
                dst[ic + c] = 0.2 * tmp[iu + c] + 0.6 * tmp[ic + c] + 0.2 * tmp[id + c];
            }
        }
    }
}

fn write_vhs_wav(
    wav_path: &Path,
    duration: f64,
    fps: f64,
    glitches: &[GlitchWindow],
    glitch_scale: f32,
    rng: &mut Rng,
) -> Result<()> {
    let sample_rate: u32 = 44_100;
    let n_samples =
        ((sample_rate as f64 * duration).round() as usize).max(sample_rate as usize / 2);
    let mut white = vec![0.0_f32; n_samples];
    for s in &mut white {
        *s = rng.normal(1.0);
    }

    let mut audio = vec![0.0_f32; n_samples];
    for (i, sample) in audio.iter_mut().enumerate().take(n_samples) {
        let t = i as f32 / sample_rate as f32;
        let hum = 0.012 * (2.0 * PI * 60.0 * t).sin() + 0.005 * (2.0 * PI * 120.0 * t).sin();
        // 5-tap moving average for warm analog tape hiss
        let mut sum = 0.0_f32;
        for k in 0..5 {
            let idx = (i + k).saturating_sub(2).min(n_samples - 1);
            sum += white[idx];
        }
        let hiss = (sum * 0.2) * 0.022;
        *sample = hum + hiss;
    }

    if glitch_scale > 0.0 {
        for g in glitches {
            let s0 = ((g.start_frame as f64 / fps) * sample_rate as f64) as usize;
            let s1 = (((g.start_frame + g.len) as f64 / fps) * sample_rate as f64) as usize;
            let s0 = s0.min(n_samples);
            let s1 = s1.min(n_samples);
            if s1 > s0 {
                let span = (s1 - s0) as f32;
                for (offset, sample) in audio[s0..s1].iter_mut().enumerate() {
                    let env = ((offset as f32 / span) * PI).sin();
                    *sample += rng.normal(0.055 * glitch_scale.min(1.5)) * env;
                }
            }
        }
    }

    let fade = ((0.15 * sample_rate as f64) as usize).min(n_samples / 3);
    for i in 0..fade {
        let k = i as f32 / fade as f32;
        audio[i] *= k;
        audio[n_samples - 1 - i] *= k;
    }

    let data_bytes = (n_samples * 2) as u32;
    let mut f = BufWriter::new(File::create(wav_path)?);
    f.write_all(b"RIFF")?;
    f.write_all(&(36 + data_bytes).to_le_bytes())?;
    f.write_all(b"WAVE")?;
    f.write_all(b"fmt ")?;
    f.write_all(&16_u32.to_le_bytes())?; // PCM chunk size
    f.write_all(&1_u16.to_le_bytes())?; // PCM format
    f.write_all(&1_u16.to_le_bytes())?; // mono
    f.write_all(&sample_rate.to_le_bytes())?;
    f.write_all(&(sample_rate * 2).to_le_bytes())?; // byte rate
    f.write_all(&2_u16.to_le_bytes())?; // block align
    f.write_all(&16_u16.to_le_bytes())?; // bits per sample
    f.write_all(b"data")?;
    f.write_all(&data_bytes.to_le_bytes())?;
    for sample in audio {
        let pcm = (sample.clamp(-0.95, 0.95) * 32767.0) as i16;
        f.write_all(&pcm.to_le_bytes())?;
    }
    f.flush()?;
    Ok(())
}

pub fn execute(
    input: &str,
    options: &Value,
    output_path: &str,
    overwrite: bool,
    dry_run: bool,
    cfg: &Value,
) -> Result<Value> {
    let input_path = media::text_path(&config::user_path(input));
    ensure!(
        Path::new(&input_path).is_file(),
        "input not found: {input_path}"
    );

    let info = media::probe(&input_path, cfg)?;
    let streams = info["streams"].as_array().context("missing streams")?;
    let video_stream = streams
        .iter()
        .find(|s| s["codec_type"] == "video")
        .context("vhs requires video or image input")?;
    let has_audio = streams.iter().any(|s| s["codec_type"] == "audio");
    let still_image = media::is_still_image(&info, &input_path);

    let s = |key: &str| string(options, key);
    let n = |key: &str, default: f64| number(options, key, default);

    let mode = s("mode");
    ensure!(
        [
            "",
            "letterbox",
            "bars",
            "pad",
            "crop",
            "stretch",
            "keep",
            "original"
        ]
        .contains(&mode.as_str()),
        "unknown vhs mode: {mode} (expected crop, letterbox, bars, pad, stretch, or keep)"
    );

    let ratio_w = n("ratio_w", 4.0);
    let ratio_h = n("ratio_h", 3.0);
    ensure!(ratio_w > 0.0 && ratio_h > 0.0, "ratio must be positive");

    let src_w = video_stream["width"].as_i64().unwrap_or(960);
    let src_h = video_stream["height"].as_i64().unwrap_or(720);

    let (mut width, mut height) = if matches!(mode.as_str(), "keep" | "original") {
        (src_w, src_h)
    } else {
        let mut w = n("width", 0.0) as i64;
        let mut h = n("height", 0.0) as i64;
        if w <= 0 && h <= 0 {
            h = 720;
            w = (h as f64 * ratio_w / ratio_h).round() as i64;
        } else if w <= 0 {
            w = (h as f64 * ratio_w / ratio_h).round() as i64;
        } else if h <= 0 {
            h = (w as f64 * ratio_h / ratio_w).round() as i64;
        }
        (w, h)
    };
    width = (width + (width % 2)).max(16);
    height = (height + (height % 2)).max(16);

    let fps_str = if s("fps").is_empty() {
        "30".to_string()
    } else {
        s("fps")
    };
    let fps: f64 = fps_str.parse().context("invalid vhs fps")?;
    ensure!(
        fps.is_finite() && fps > 0.0 && fps <= 120.0,
        "invalid vhs fps"
    );

    let source_duration = number(&info["format"], "duration", 0.0);
    let target_duration = if still_image {
        let d = n("duration", 6.0);
        ensure!(d.is_finite() && d > 0.0, "vhs duration must be positive");
        Some(d)
    } else if !options["duration"].is_null() {
        let d = n("duration", 0.0);
        ensure!(d.is_finite() && d > 0.0, "vhs duration must be positive");
        Some(d)
    } else if source_duration > 0.0 {
        Some(source_duration)
    } else {
        None
    };

    let noise = n("noise", 18.0) as f32;
    ensure!(
        noise.is_finite() && (0.0..=100.0).contains(&noise),
        "vhs noise must be between 0 and 100"
    );
    let glitch = n("glitch", 1.0) as f32;
    ensure!(
        glitch.is_finite() && (0.0..=3.0).contains(&glitch),
        "vhs glitch must be between 0 and 3"
    );
    let scanlines = n("scanlines", 0.15) as f32;
    ensure!(
        scanlines.is_finite() && (0.0..=0.5).contains(&scanlines),
        "vhs scanlines must be between 0 and 0.5"
    );
    let audio_enabled = options
        .get("audio")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let target = if output_path.is_empty() {
        media::unique_output(&input_path, "_vhs", "mp4", "")
    } else {
        media::text_path(&config::user_path(output_path))
    };
    media::protect_output(&target, std::slice::from_ref(&input_path), overwrite)?;

    let pad_color = if s("pad_color").is_empty() {
        "black".to_string()
    } else {
        s("pad_color")
    };
    let framing_vf = match mode.as_str() {
        "" | "letterbox" | "bars" | "pad" => format!(
            "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color={pad_color},setsar=1,fps={fps_str}"
        ),
        "crop" => format!(
            "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height},setsar=1,fps={fps_str}"
        ),
        "stretch" => format!("scale={width}:{height},setsar=1,fps={fps_str}"),
        "keep" | "original" => format!("scale={width}:{height},setsar=1,fps={fps_str}"),
        _ => bail!("unknown vhs mode"),
    };

    if dry_run {
        return Ok(json!({
            "engine": "native_vhs",
            "input": input_path,
            "target": target,
            "width": width,
            "height": height,
            "fps": fps,
            "duration": target_duration,
            "mode": if mode.is_empty() { "letterbox" } else { mode.as_str() },
            "audio": audio_enabled,
            "commands": [["ffmpeg", "-i", input_path, "<native_vhs_filter>", target]]
        }));
    }

    let ffmpeg = config::tool(cfg, "ffmpeg");
    let w = width as usize;
    let h = height as usize;
    let frame_bytes = w * h * 3;
    let est_duration = target_duration.unwrap_or(6.0);
    let est_frames = ((est_duration * fps).round() as usize).max(1);

    let mut rng = Rng::new(42);
    let glitches = if glitch > 0.0 {
        schedule_glitches(est_frames, fps, h, &mut rng)
    } else {
        Vec::new()
    };

    // Prepare synthesized VHS tape audio (temp file cleaned up automatically on drop)
    let tmp_dir = tempfile::tempdir()?;
    let wav_path = tmp_dir.path().join("vhs_tape.wav");
    if audio_enabled {
        write_vhs_wav(&wav_path, est_duration, fps, &glitches, glitch, &mut rng)?;
    }

    // Spawn decoder: input -> raw RGB24 frames
    let mut dec_args: Vec<String> = vec!["-nostdin".into(), "-v".into(), "error".into()];
    if still_image {
        dec_args.extend(["-loop".into(), "1".into()]);
    }
    dec_args.extend(["-i".into(), input_path.clone()]);
    if let Some(d) = target_duration {
        dec_args.extend(["-t".into(), format!("{d}")]);
    }
    dec_args.extend([
        "-vf".into(),
        framing_vf,
        "-f".into(),
        "rawvideo".into(),
        "-pix_fmt".into(),
        "rgb24".into(),
        "-".into(),
    ]);

    let mut decoder = Command::new(&ffmpeg)
        .args(&dec_args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("start ffmpeg decoder")?;

    // Spawn encoder: processed RGB24 stdin + audio -> final MP4
    let mut enc_args: Vec<String> = vec![
        "-nostdin".into(),
        "-v".into(),
        "error".into(),
        if overwrite { "-y" } else { "-n" }.into(),
        "-f".into(),
        "rawvideo".into(),
        "-vcodec".into(),
        "rawvideo".into(),
        "-s".into(),
        format!("{w}x{h}"),
        "-pix_fmt".into(),
        "rgb24".into(),
        "-r".into(),
        fps_str.clone(),
        "-i".into(),
        "-".into(),
    ];

    if audio_enabled {
        if has_audio {
            enc_args.extend(["-i".into(), input_path.clone()]);
            enc_args.extend(["-i".into(), media::text_path(&wav_path)]);
            enc_args.extend([
                "-filter_complex".into(),
                "[1:a]highpass=f=85,lowpass=f=7200,acompressor=threshold=-18dB:ratio=3:attack=10:release=100[va];[2:a]volume=0.55[vt];[va][vt]amix=inputs=2:duration=first[aout]".into(),
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                "[aout]".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "128k".into(),
            ]);
        } else {
            enc_args.extend(["-i".into(), media::text_path(&wav_path)]);
            enc_args.extend([
                "-map".into(),
                "0:v:0".into(),
                "-map".into(),
                "1:a:0".into(),
                "-c:a".into(),
                "aac".into(),
                "-b:a".into(),
                "128k".into(),
            ]);
        }
    } else if has_audio {
        enc_args.extend([
            "-i".into(),
            input_path.clone(),
            "-map".into(),
            "0:v:0".into(),
            "-map".into(),
            "1:a:0".into(),
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "128k".into(),
        ]);
    } else {
        enc_args.extend(["-map".into(), "0:v:0".into(), "-an".into()]);
    }

    enc_args.extend([
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        "medium".into(),
        "-crf".into(),
        "19".into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
        "-movflags".into(),
        "+faststart".into(),
        "-shortest".into(),
        target.clone(),
    ]);

    let mut encoder = Command::new(&ffmpeg)
        .args(&enc_args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("start ffmpeg encoder")?;

    let mut dec_out = decoder.stdout.take().unwrap();
    let mut enc_in = encoder.stdin.take().unwrap();

    // Precompute vignette and scanline masks
    let mut vignette = vec![1.0_f32; w * h];
    let hw = w as f32 * 0.5;
    let hh = h as f32 * 0.5;
    for y in 0..h {
        let ny = (y as f32 - hh) / hh;
        for x in 0..w {
            let nx = (x as f32 - hw) / hw;
            vignette[y * w + x] = (1.0 - 0.18 * (nx * nx + ny * ny)).clamp(0.72, 1.0);
        }
    }

    // Reusable working buffers
    let mut raw_buf = vec![0_u8; frame_bytes];
    let mut blur_tmp = vec![0.0_f32; frame_bytes];
    let mut img = vec![0.0_f32; frame_bytes];
    let mut shifted = vec![0.0_f32; frame_bytes];
    let mut y_plane = vec![0.0_f32; w * h];
    let mut y_blur = vec![0.0_f32; w * h];
    let mut u_plane = vec![0.0_f32; w * h];
    let mut v_plane = vec![0.0_f32; w * h];
    let mut u_blur = vec![0.0_f32; w * h];
    let mut v_blur = vec![0.0_f32; w * h];
    let mut prefix = vec![0.0_f64; w + 32];
    let mut out_buf = vec![0_u8; frame_bytes];
    let mut row_shifts = vec![0_isize; h];

    let noise_luma_std = (noise / 18.0) * 9.5;
    let noise_chroma_std = (noise / 18.0) * 3.5;
    let hs_lines = ((h as f32 * 0.02).round() as usize).clamp(8, 16);
    let chroma_radius = ((8.0 * glitch.clamp(0.4, 1.5)).round() as usize).clamp(2, 12);

    let mut frame_idx = 0_usize;
    loop {
        // Read one complete raw frame
        let mut read_total = 0;
        while read_total < frame_bytes {
            let n = dec_out.read(&mut raw_buf[read_total..])?;
            if n == 0 {
                break;
            }
            read_total += n;
        }
        if read_total < frame_bytes {
            break;
        }

        // 1. Subtle optical softness
        soft_blur_rgb(&raw_buf, &mut img, &mut blur_tmp, w, h);

        // 2. Global subtle jitter + per-scanline organic wobble + glitch tears + bottom head-switching
        let jitter_x = (rng.normal(0.7) * glitch.min(1.5)).round() as isize;
        let jitter_y: isize = if rng.f32() < 0.08 * glitch.min(1.5) {
            1
        } else {
            0
        };
        let drift_x = if still_image {
            ((frame_idx as f32 / est_frames.max(1) as f32) * 2.0 * PI * 1.5).sin() * 2.0
        } else {
            0.0
        }
        .round() as isize;

        let phase = frame_idx as f32 * 0.45;
        for (y, shift) in row_shifts.iter_mut().enumerate().take(h) {
            let yf = y as f32;
            let w_val = (yf * 0.045 + phase).sin() * 1.1 + (yf * 0.17 - phase * 1.7).sin() * 0.6;
            *shift = (w_val * glitch.min(1.5)).round() as isize + jitter_x + drift_x;
        }

        let mut glitch_strength = 0.0_f32;
        let mut glitch_band: Option<(usize, usize)> = None;
        for g in &glitches {
            if frame_idx >= g.start_frame && frame_idx < g.start_frame + g.len {
                let prog = (frame_idx - g.start_frame) as f32 / g.len as f32;
                glitch_strength = (prog * PI).sin();
                let band_y = (g.y_center + (prog - 0.5) * 90.0) as isize;
                let band_h = (28.0 + 24.0 * glitch_strength) as isize;
                let y0 = (band_y - band_h / 2).clamp(0, h as isize) as usize;
                let y1 = (band_y + band_h / 2).clamp(0, h as isize) as usize;
                glitch_band = Some((y0, y1));
                for shift in &mut row_shifts[y0..y1] {
                    let tear = rng.uniform(-18.0, 18.0) * glitch_strength * glitch;
                    *shift += tear.round() as isize;
                }
                break;
            }
        }

        if glitch > 0.0 {
            let hs_sign = if rng.f32() > 0.2 { 1.0_f32 } else { -1.0_f32 };
            for shift in &mut row_shifts[(h - hs_lines)..h] {
                let hs = rng.uniform(6.0, 22.0) * hs_sign * glitch.min(1.5);
                *shift += hs.round() as isize;
            }
        }

        // Apply per-row horizontal shift + optional 1px vertical jitter
        for (y, &sh) in row_shifts.iter().enumerate().take(h) {
            let src_y = ((y as isize - jitter_y).rem_euclid(h as isize)) as usize;
            let dst_row = y * w * 3;
            let src_row = src_y * w * 3;
            for x in 0..w {
                let src_x = ((x as isize - sh).rem_euclid(w as isize)) as usize;
                let d = dst_row + x * 3;
                let s_i = src_row + src_x * 3;
                shifted[d] = img[s_i];
                shifted[d + 1] = img[s_i + 1];
                shifted[d + 2] = img[s_i + 2];
            }
        }

        // 3. RGB -> YUV
        for i in 0..(w * h) {
            let p = i * 3;
            let r = shifted[p];
            let g = shifted[p + 1];
            let b = shifted[p + 2];
            y_plane[i] = 0.299 * r + 0.587 * g + 0.114 * b;
            u_plane[i] = -0.14713 * r - 0.28886 * g + 0.436 * b;
            v_plane[i] = 0.615 * r - 0.51499 * g - 0.10001 * b;
        }

        // Horizontal chroma blur (authentic low VHS chroma bandwidth) & luma haloing
        horizontal_box_blur(&u_plane, &mut u_blur, &mut prefix, w, h, chroma_radius);
        horizontal_box_blur(&v_plane, &mut v_blur, &mut prefix, w, h, chroma_radius);
        horizontal_box_blur(&y_plane, &mut y_blur, &mut prefix, w, h, 2);

        let u_shift = (4.0 * glitch + 6.0 * glitch_strength * glitch).round() as isize;
        let v_shift = (5.0 * glitch - 4.0 * glitch_strength * glitch).round() as isize;

        for y in 0..h {
            let row = y * w;
            for x in 0..w {
                let idx = row + x;
                let yv = (y_plane[idx] + 0.35 * (y_plane[idx] - y_blur[idx])).clamp(0.0, 255.0);
                let ux = ((x as isize - u_shift).rem_euclid(w as isize)) as usize;
                let vx = ((x as isize - v_shift).rem_euclid(w as isize)) as usize;
                let uv = u_blur[row + ux];
                let vv = v_blur[row + vx];
                let p = idx * 3;
                img[p] = (yv + 1.13983 * vv).clamp(0.0, 255.0);
                img[p + 1] = (yv - 0.39465 * uv - 0.58060 * vv).clamp(0.0, 255.0);
                img[p + 2] = (yv + 2.03211 * uv).clamp(0.0, 255.0);
            }
        }

        // 4. Subtle RGB chromatic aberration (R +2, B -2)
        let rgb_shift = (2.0 * glitch).round() as isize;
        if rgb_shift != 0 {
            for y in 0..h {
                let row = y * w * 3;
                for x in 0..w {
                    let rx = ((x as isize - rgb_shift).rem_euclid(w as isize)) as usize;
                    let bx = ((x as isize + rgb_shift).rem_euclid(w as isize)) as usize;
                    let d = row + x * 3;
                    shifted[d] = img[row + rx * 3];
                    shifted[d + 1] = img[d + 1];
                    shifted[d + 2] = img[row + bx * 3 + 2];
                }
            }
            img.copy_from_slice(&shifted);
        }

        // 5. Tracking glitch band snow + thin 1px white horizontal dropout streaks
        if let Some((y0, y1)) = glitch_band {
            let std = 48.0 * glitch_strength * glitch.min(1.5);
            for y in y0..y1 {
                for x in 0..w {
                    let n_val = rng.normal(std);
                    let p = (y * w + x) * 3;
                    img[p] = (img[p] + n_val).clamp(0.0, 255.0);
                    img[p + 1] = (img[p + 1] + n_val).clamp(0.0, 255.0);
                    img[p + 2] = (img[p + 2] + n_val).clamp(0.0, 255.0);
                }
            }
            let n_streaks = (4.0 + 6.0 * glitch_strength) as usize;
            for _ in 0..n_streaks {
                let sy = rng.usize_range(y0, y1.max(y0 + 1));
                let sx = rng.usize_range(0, w.saturating_sub(120).max(1));
                let slen = rng.usize_range(40, 220).min(w - sx);
                let boost = rng.uniform(90.0, 180.0);
                for x in sx..(sx + slen) {
                    let p = (sy * w + x) * 3;
                    img[p] = (img[p] + boost).clamp(0.0, 255.0);
                    img[p + 1] = (img[p + 1] + boost).clamp(0.0, 255.0);
                    img[p + 2] = (img[p + 2] + boost).clamp(0.0, 255.0);
                }
            }
        }

        // Occasional tiny 1px random tape dropouts on any frame
        if glitch > 0.0 {
            let n_dropouts = rng.usize_range(1, 4);
            for _ in 0..n_dropouts {
                let sy = rng.usize_range(0, h);
                let sx = rng.usize_range(0, w.saturating_sub(40).max(1));
                let slen = rng.usize_range(12, 75).min(w - sx);
                let val = if rng.f32() < 0.7 { 235.0_f32 } else { 25.0_f32 };
                for x in sx..(sx + slen) {
                    let p = (sy * w + x) * 3;
                    img[p] = 0.55 * img[p] + 0.45 * val;
                    img[p + 1] = 0.55 * img[p + 1] + 0.45 * val;
                    img[p + 2] = 0.55 * img[p + 2] + 0.45 * val;
                }
            }

            // Head-switching static strip at bottom
            for y in (h - hs_lines)..h {
                for x in 0..w {
                    let n_val = rng.normal(35.0 * glitch.min(1.5));
                    let p = (y * w + x) * 3;
                    img[p] = (img[p] + n_val).clamp(0.0, 255.0);
                    img[p + 1] = (img[p + 1] + n_val).clamp(0.0, 255.0);
                    img[p + 2] = (img[p + 2] + n_val).clamp(0.0, 255.0);
                }
            }
        }

        // 6-8. Analog grain, vintage tone curve (lifted blacks), scanlines, vignette -> u8
        for y in 0..h {
            let scan_k = if y % 2 == 1 { 1.0 - scanlines } else { 1.0 };
            for x in 0..w {
                let idx = y * w + x;
                let p = idx * 3;
                let vig = vignette[idx] * scan_k;
                let ln = if noise > 0.0 {
                    rng.normal(noise_luma_std)
                } else {
                    0.0
                };
                let cr = if noise > 0.0 {
                    rng.normal(noise_chroma_std)
                } else {
                    0.0
                };
                let cg = if noise > 0.0 {
                    rng.normal(noise_chroma_std)
                } else {
                    0.0
                };
                let cb = if noise > 0.0 {
                    rng.normal(noise_chroma_std)
                } else {
                    0.0
                };

                let r = (18.0 + (img[p] + ln + cr).clamp(0.0, 255.0) * (224.0 / 255.0)) * 1.01;
                let g = (18.0 + (img[p + 1] + ln + cg).clamp(0.0, 255.0) * (224.0 / 255.0)) * 0.995;
                let b = (18.0 + (img[p + 2] + ln + cb).clamp(0.0, 255.0) * (224.0 / 255.0)) * 0.975
                    + 4.0;

                out_buf[p] = (r.clamp(0.0, 255.0) * vig).clamp(0.0, 255.0) as u8;
                out_buf[p + 1] = (g.clamp(0.0, 255.0) * vig).clamp(0.0, 255.0) as u8;
                out_buf[p + 2] = (b.clamp(0.0, 255.0) * vig).clamp(0.0, 255.0) as u8;
            }
        }

        enc_in.write_all(&out_buf)?;
        frame_idx += 1;
    }

    drop(enc_in);
    let dec_status = decoder.wait_with_output()?;
    let enc_status = encoder.wait_with_output()?;
    ensure!(
        dec_status.status.success(),
        "ffmpeg decoder failed: {}",
        String::from_utf8_lossy(&dec_status.stderr)
    );
    ensure!(
        enc_status.status.success(),
        "ffmpeg encoder failed: {}",
        String::from_utf8_lossy(&enc_status.stderr)
    );
    ensure!(frame_idx > 0, "no frames decoded from input");

    let _ = boolean(options, "audio");
    Ok(json!({
        "status": "done",
        "title": "vhs",
        "source": input_path,
        "target": target,
        "width": width,
        "height": height,
        "fps": fps,
        "frames": frame_idx,
        "audio": audio_enabled
    }))
}
