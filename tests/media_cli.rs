use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};
struct Fixture {
    directory: tempfile::TempDir,
    input: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("sample video.mp4");
        let output = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=160x90:rate=25",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000",
                "-t",
                "3",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&input)
            .output()
            .expect("FFmpeg is required for integration tests");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        Self { directory, input }
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_mediacli"))
            .args(args)
            .env("HOME", self.directory.path())
            .env("USERPROFILE", self.directory.path())
            .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
            .env("XDG_DATA_HOME", self.directory.path().join("data"))
            .env("APPDATA", self.directory.path().join("config"))
            .env_remove("MEDIACLI_SERVER")
            .env_remove("MEDIACLI_TOKEN")
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }
}
fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}
fn probe(path: &Path) -> Value {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_format",
            "-show_streams",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(output.status.success());
    serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn cli_encodes_trims_filters_and_extracts_audio() {
    let f = Fixture::new();
    let trimmed = f.path("trimmed.mp4");
    f.ok(&[
        "trim",
        text(&f.input),
        "--start",
        "1",
        "--end",
        "2",
        "-o",
        text(&trimmed),
        "--json",
    ]);
    let info = probe(&trimmed);
    let duration = info["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((duration - 1.0).abs() < 0.15);
    let scaled = f.path("scaled.mp4");
    f.ok(&[
        "scale",
        text(&f.input),
        "--width",
        "80",
        "--height",
        "46",
        "-o",
        text(&scaled),
    ]);
    let info = probe(&scaled);
    assert_eq!(info["streams"][0]["width"], 80);
    let audio = f.path("audio.flac");
    f.ok(&[
        "convert",
        text(&f.input),
        "--preset",
        "audio_flac",
        "-o",
        text(&audio),
    ]);
    assert_eq!(probe(&audio)["streams"][0]["codec_type"], "audio");
    let volume = f.path("volume.mp4");
    f.ok(&[
        "audio",
        text(&f.input),
        "--volume",
        "0.5",
        "-o",
        text(&volume),
    ]);
    let waveform = f.ok(&["waveform", text(&f.input), "--columns", "16", "--json"]);
    assert_eq!(waveform.as_array().unwrap().len(), 16);
}
#[test]
fn projects_round_trip_and_invalid_jobs_preserve_sources() {
    let f = Fixture::new();
    let original = std::fs::read(&f.input).unwrap();
    let project = f.path("project.json");
    f.ok(&[
        "pipeline",
        text(&f.input),
        "--op",
        "trim={\"start\":\"0.5\",\"end\":\"1.5\",\"mode\":\"reencode\"}",
        "--save-project",
        text(&project),
    ]);
    let result = f.path("project-output.mp4");
    f.ok(&["pipeline", "--project", text(&project), "-o", text(&result)]);
    assert!(result.is_file());
    let output = f.run(&[
        "convert",
        text(&f.input),
        "-o",
        text(&f.input),
        "--overwrite",
    ]);
    assert!(!output.status.success());
    assert_eq!(std::fs::read(&f.input).unwrap(), original);
    let output = f.run(&["trim", text(&f.input), "--start", "2", "--end", "1"]);
    assert!(!output.status.success());
    let output = f.run(&[
        "convert",
        text(&f.input),
        "--vcodec",
        "copy",
        "--op",
        "scale={\"width\":80}",
        "--dry-run",
    ]);
    assert!(!output.status.success());
}
#[test]
fn aspect_concat_ranges_size_and_metadata_work() {
    let f = Fixture::new();
    for mode in ["crop", "letterbox", "blur", "stretch"] {
        let output = f.path(&format!("{mode}.mp4"));
        f.ok(&[
            "aspect",
            text(&f.input),
            "--ratio",
            "1:1",
            "--width",
            "90",
            "--height",
            "90",
            "--mode",
            mode,
            "-o",
            text(&output),
        ]);
        assert_eq!(probe(&output)["streams"][0]["width"], 90);
    }
    let joined = f.path("joined.mp4");
    f.ok(&[
        "concat",
        text(&f.input),
        text(&f.input),
        "--mode",
        "filter",
        "-o",
        text(&joined),
    ]);
    let seconds = probe(&joined)["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((seconds - 6.0).abs() < 0.2);
    let ranges = f.path("ranges.mp4");
    f.ok(&[
        "ranges",
        text(&f.input),
        "--range",
        "0..0.5",
        "--range",
        "1..1.5",
        "--join",
        "-o",
        text(&ranges),
    ]);
    assert!(ranges.is_file());
    let small = f.path("small.mp4");
    f.ok(&[
        "size",
        text(&f.input),
        "--size-mb",
        "0.2",
        "--two-pass",
        "-o",
        text(&small),
    ]);
    assert!(small.is_file());
    let tagged = f.path("tagged.mp4");
    f.ok(&[
        "metadata",
        text(&f.input),
        "--title",
        "Rust test",
        "-o",
        text(&tagged),
    ]);
    assert_eq!(probe(&tagged)["format"]["tags"]["title"], "Rust test");
}
#[test]
fn dry_run_and_batch_validation_do_not_start_media_tools() {
    let f = Fixture::new();
    let output = f.path("dry-run.mp4");
    let plan = f.ok(&[
        "convert",
        text(&f.input),
        "-o",
        text(&output),
        "--dry-run",
        "--json",
    ]);
    assert!(plan["commands"].is_array());
    assert!(!output.exists());
    let destination = f.path("batch");
    let report = f.ok(&[
        "batch",
        text(&f.input),
        "--op",
        "transcode={\"vcodec\":\"libx264\",\"acodec\":\"aac\",\"container\":\"mp4\"}",
        "--output-dir",
        text(&destination),
        "--dry-run",
        "--json",
    ]);
    assert_eq!(report["valid_count"], json!(1));
    assert!(!destination.exists());
    assert_eq!(f.run(&["trim", "--unknown"]).status.code(), Some(2));
}

#[test]
fn configuration_dry_run_never_changes_saved_settings() {
    let fixture = Fixture::new();
    fixture.ok(&["config", "set", "language", "ru"]);
    fixture.ok(&["config", "set", "language", "en"]);
    fixture.ok(&["config", "set", "language", "ru", "--dry-run"]);
    let saved = fixture.ok(&["config", "get", "--json"]);
    assert_eq!(saved["language"], "en");
    assert_eq!(
        fixture
            .run(&["config", "set", "bg_queue_max", "0"])
            .status
            .code(),
        Some(2)
    );
    for args in [
        vec!["trim"],
        vec!["convert", "--preset", "standard_mp4"],
        vec!["probe", "one", "two"],
        vec!["download", "--background", "https://example.com"],
    ] {
        assert_eq!(fixture.run(&args).status.code(), Some(2), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn real_ytdlp_chunked_download_resumes_and_runs_external_conversion() {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
        time::Duration,
    };
    let fixture = Fixture::new();
    let executable = which::which("yt-dlp").expect("yt-dlp is required for integration tests");
    let hash = "a".repeat(64);
    let tools = fixture.directory.path().join("data/mediacli/tools/yt-dlp");
    std::fs::create_dir_all(tools.join(&hash)).unwrap();
    std::fs::copy(executable, tools.join(&hash).join("yt-dlp")).unwrap();
    mediacli::storage::write_json(&tools.join("current.json"), &json!({"sha256":hash,"checked_at":std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()})).unwrap();

    let bytes = Arc::new(std::fs::read(&fixture.input).unwrap());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let stopped = Arc::new(AtomicBool::new(false));
    let stop = stopped.clone();
    let range_count = Arc::new(AtomicUsize::new(0));
    let ranges = range_count.clone();
    let thread = std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(3)))
                        .unwrap();
                    let mut request = [0_u8; 8192];
                    let read = stream.read(&mut request).unwrap_or(0);
                    let request = String::from_utf8_lossy(&request[..read]);
                    let head = request.starts_with("HEAD");
                    let range = request
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("range").then_some(value.trim())
                        })
                        .and_then(|value| value.strip_prefix("bytes="))
                        .and_then(|value| value.split_once('-'));
                    let (start, end) = if let Some((start, end)) = range {
                        ranges.fetch_add(1, Ordering::Relaxed);
                        let start = start.parse::<usize>().unwrap();
                        let end = end
                            .parse::<usize>()
                            .unwrap_or(bytes.len() - 1)
                            .min(bytes.len() - 1);
                        (start, end)
                    } else {
                        (0, bytes.len() - 1)
                    };
                    let status = if range.is_some() {
                        "206 Partial Content"
                    } else {
                        "200 OK"
                    };
                    let content_range = if range.is_some() {
                        format!("Content-Range: bytes {start}-{end}/{}\r\n", bytes.len())
                    } else {
                        String::new()
                    };
                    let header = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: video/mp4\r\nAccept-Ranges: bytes\r\n{content_range}Content-Length: {}\r\nConnection: close\r\n\r\n",
                        end - start + 1
                    );
                    let _ = stream.write_all(header.as_bytes());
                    if !head {
                        let _ = stream.write_all(&bytes[start..=end]);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Err(_) => break,
            }
        }
    });
    let output = fixture.path("downloads");
    std::fs::create_dir_all(&output).unwrap();
    let original = std::fs::read(&fixture.input).unwrap();
    // Seed a partial download to verify that block requests resume the existing file.
    std::fs::write(output.join("clip.mp4.part"), &original[..4096]).unwrap();
    let url = format!("http://127.0.0.1:{port}/clip.mp4");
    let result = fixture.run(&[
        "download",
        &url,
        "--http-chunk-size",
        "16K",
        "--output-template",
        "clip.%(ext)s",
        "--output-dir",
        text(&output),
        "--transcode",
        "external",
        "--preset",
        "standard_mp4",
        "--proxy-mode",
        "none",
        "--fields",
        "{\"embed_metadata\":false,\"embed_thumbnail\":false,\"embed_chapters\":false}",
        "--json",
    ]);
    stopped.store(true, Ordering::Relaxed);
    thread.join().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        range_count.load(Ordering::Relaxed) > 1,
        "expected multiple HTTP block requests"
    );
    assert_eq!(std::fs::read(output.join("clip.mp4")).unwrap(), original);
    assert!(!output.join("clip.mp4.part").exists());
    let files = std::fs::read_dir(&output)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    assert!(
        files
            .iter()
            .any(|p| p.file_name().unwrap().to_string_lossy().contains("_mp4")),
        "external conversion missing: {files:?}"
    );
}
#[test]
fn cli_timeout_waits_for_process_finalization() {
    let fixture = Fixture::new();
    let result = fixture.run(&[
        "filter",
        text(&fixture.input),
        "--vf",
        "realtime",
        "--timeout",
        "100ms",
        "-o",
        text(&fixture.path("timeout.mp4")),
    ]);
    assert_eq!(result.status.code(), Some(124));
}
#[test]
fn cookies_are_private_and_dry_run_keeps_them_unchanged() {
    let fixture = Fixture::new();
    let file = fixture.path("cookies.txt");
    fixture.ok(&[
        "cookies",
        "add",
        ".example.com",
        "session",
        "secret",
        "--file",
        text(&file),
    ]);
    let saved = std::fs::read(&file).unwrap();
    fixture.ok(&[
        "cookies",
        "add",
        ".example.com",
        "other",
        "value",
        "--file",
        text(&file),
        "--dry-run",
    ]);
    assert_eq!(std::fs::read(&file).unwrap(), saved);
    let cookies = fixture.ok(&["cookies", "list", "--file", text(&file), "--json"]);
    assert_eq!(cookies.as_array().unwrap().len(), 1);
    assert_eq!(cookies[0]["value"], "secret");
}

#[test]
fn ytdlp_prefers_high_quality_premerged_video_over_lower_separate_tracks() {
    let fixture = Fixture::new();
    let info = json!({
        "id":"fixture", "title":"Selection fixture", "extractor":"generic", "webpage_url":"https://example.com/video",
        "formats":[
            {"format_id":"audio", "url":"https://example.com/audio.m4a", "ext":"m4a", "vcodec":"none", "acodec":"aac"},
            {"format_id":"video720", "url":"https://example.com/video.mp4", "ext":"mp4", "height":720, "width":1280, "fps":30, "vcodec":"avc1", "acodec":"none"},
            {"format_id":"combined1080", "url":"https://example.com/combined.mp4", "ext":"mp4", "height":1080, "width":1920, "fps":30, "vcodec":"avc1", "acodec":"aac"}
        ]
    });
    let info_path = fixture.path("formats.json");
    std::fs::write(&info_path, serde_json::to_vec(&info).unwrap()).unwrap();
    for codec in ["auto", "h264"] {
        let expression = mediacli::download::format_expression("1080", "30", codec);
        let output = Command::new("yt-dlp")
            .args([
                "--ignore-config",
                "--load-info-json",
                text(&info_path),
                "--skip-download",
                "-f",
                &expression,
                "--print",
                "%(format_id)s",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            "combined1080"
        );
    }
}

#[test]
fn vhs_filter_supports_crop_bars_and_still_images() {
    let f = Fixture::new();

    // 1. Video with side-cropping to 4:3
    let cropped = f.path("vhs_crop.mp4");
    f.ok(&[
        "vhs",
        text(&f.input),
        "--mode",
        "crop",
        "--ratio",
        "4:3",
        "--height",
        "240",
        "-o",
        text(&cropped),
        "--json",
    ]);
    let info = probe(&cropped);
    assert_eq!(info["streams"][0]["width"], 320);
    assert_eq!(info["streams"][0]["height"], 240);

    // 2. Video with letterbox bars to 4:3
    let bars = f.path("vhs_bars.mp4");
    f.ok(&[
        "vhs",
        text(&f.input),
        "--mode",
        "bars",
        "--ratio",
        "4:3",
        "--height",
        "240",
        "--pad-color",
        "black",
        "-o",
        text(&bars),
        "--json",
    ]);
    let info = probe(&bars);
    assert_eq!(info["streams"][0]["width"], 320);
    assert_eq!(info["streams"][0]["height"], 240);

    // 3. Still image converted into a short 4:3 VHS video
    let image = f.path("still.png");
    let status = Command::new("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=c=white:s=200x200:d=1",
            "-frames:v",
            "1",
        ])
        .arg(&image)
        .status()
        .unwrap();
    assert!(status.success());

    let from_image = f.path("vhs_image.mp4");
    f.ok(&[
        "vhs",
        text(&image),
        "--mode",
        "letterbox",
        "--pad-color",
        "white",
        "--duration",
        "2",
        "--height",
        "240",
        "-o",
        text(&from_image),
        "--json",
    ]);
    let info = probe(&from_image);
    assert_eq!(info["streams"][0]["width"], 320);
    assert_eq!(info["streams"][0]["height"], 240);
    let dur = info["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((dur - 2.0).abs() < 0.25);
    assert!(
        info["streams"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["codec_type"] == "audio"),
        "expected synthesized VHS tape audio track for still image"
    );

    // 4. Invalid VHS mode is rejected
    let invalid = f.run(&["vhs", text(&f.input), "--mode", "invalid_mode", "--dry-run"]);
    assert!(!invalid.status.success());
}
