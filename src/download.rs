use crate::{
    config::{self, boolean, string},
    media::{self, Plan},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::path::Path;

pub fn format_expression(quality: &str, fps: &str, codec: &str) -> String {
    let height = if quality.is_empty() {
        String::new()
    } else {
        format!("[height<={quality}]")
    };
    let rate = if fps.is_empty() {
        String::new()
    } else {
        format!("[fps<={fps}]")
    };
    let video = match codec {
        "av1" => "[vcodec~='^av0?1']",
        "vp9" => "[vcodec~='^vp0?9']",
        "h264" => "[vcodec~='^avc']",
        _ => "",
    };
    if video.is_empty() {
        format!("bv*{height}{rate}+ba/b{height}{rate}")
    } else {
        format!(
            "bv*{height}{rate}{video}+ba/b{height}{rate}{video}/bv*{height}{rate}+ba/b{height}{rate}"
        )
    }
}

/// Accept positive byte sizes with yt-dlp's binary unit suffixes, or 0 to disable.
pub fn validate_chunk_size(value: &str) -> Result<()> {
    if value.is_empty() || value == "0" {
        return Ok(());
    }
    let numeric = value.trim_end_matches(|character: char| character.is_ascii_alphabetic());
    let suffix = &value[numeric.len()..];
    let valid_number = !numeric.is_empty()
        && numeric
            .chars()
            .all(|character| character.is_ascii_digit() || character == '.')
        && numeric
            .parse::<f64>()
            .is_ok_and(|number| number.is_finite() && number >= 1.0);
    ensure!(
        valid_number
            && [
                "", "K", "M", "G", "T", "P", "E", "k", "m", "g", "t", "p", "e"
            ]
            .contains(&suffix),
        "invalid HTTP chunk size: use a positive size such as 10M, or 0 to disable"
    );
    Ok(())
}

fn uses_external(options: &Value, cfg: &Value) -> bool {
    string(cfg, "transcode_mode") == "external"
        && !boolean(options, "audio_only")
        && !["default", "audio_mp3", "audio_flac"]
            .contains(&string(options, "video_preset").as_str())
}

pub fn checked_options(fields: &Value, cfg: &Value, thumbnail_only: bool) -> Result<Value> {
    let defaults = config::download_fields();
    let mut options = defaults.clone();
    config::merge(&mut options, fields)?;
    for key in [
        "audio_format",
        "video_preset",
        "concurrent_fragments",
        "cookies_mode",
        "cookies_browser",
        "cookies_file",
        "proxy_mode",
        "proxy_url",
        "sub_langs",
    ] {
        let value = string(fields, key);
        if value.is_empty() || value == "default" {
            options[key] = json!(string(cfg, key));
        }
    }
    for key in ["no_mtime", "windows_filenames", "use_archive"] {
        if fields.get(key).is_none() {
            options[key] = cfg[key].clone();
        }
    }

    let s = |key: &str| string(&options, key);
    let b = |key: &str| boolean(&options, key);
    let russian = string(cfg, "language").starts_with("ru");
    let mut problems = Vec::new();
    let mut check = |valid: bool, ru: &str, en: &str| {
        if !valid {
            problems.push(if russian { ru } else { en }.to_owned());
        }
    };
    for (key, default) in defaults.as_object().unwrap() {
        if let Some(value) = fields.get(key) {
            let valid = if default.is_boolean() {
                value.is_boolean()
            } else {
                value.is_string() || value.is_number()
            };
            check(
                valid,
                &format!("Некорректное значение поля {key}."),
                &format!("Invalid value for {key}."),
            );
        }
    }
    let chunk_size = s("http_chunk_size");
    check(
        validate_chunk_size(&chunk_size).is_ok(),
        "Некорректный размер HTTP-блока. Укажите, например, 10M или 0 для отключения.",
        "Invalid HTTP chunk size. Use a size such as 10M, or 0 to disable.",
    );
    check(
        s("concurrent_fragments")
            .parse::<u32>()
            .is_ok_and(|count| (1..=64).contains(&count)),
        "Число одновременных фрагментов должно быть от 1 до 64.",
        "Concurrent fragments must be between 1 and 64.",
    );
    let retries = s("retries");
    check(
        retries.is_empty() || retries == "infinite" || retries.parse::<u32>().is_ok(),
        "Укажите неотрицательное число повторов или infinite.",
        "Enter a non-negative retry count or infinite.",
    );
    let cookies = s("cookies_mode");
    check(
        ["none", "file", "browser"].contains(&cookies.as_str()),
        "Некорректный режим cookies.",
        "Invalid cookies mode.",
    );
    check(
        cookies != "file" || !s("cookies_file").trim().is_empty(),
        "Укажите файл cookies.",
        "Choose a cookies file.",
    );
    let metadata = config::metadata();
    let browser = s("cookies_browser");
    let browser_name = browser.split(['+', ':']).next().unwrap_or("").trim();
    check(
        cookies != "browser"
            || metadata["browsers"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| {
                    entry
                        .as_str()
                        .is_some_and(|name| name.eq_ignore_ascii_case(browser_name))
                }),
        "Выберите браузер для cookies.",
        "Choose a supported browser for cookies.",
    );
    let proxy = s("proxy_mode");
    check(
        ["system", "none", "custom"].contains(&proxy.as_str()),
        "Некорректный режим прокси.",
        "Invalid proxy mode.",
    );
    check(
        proxy != "custom" || !s("proxy_url").trim().is_empty(),
        "Укажите адрес прокси.",
        "Enter the proxy URL.",
    );
    check(
        !b("use_archive") || !string(cfg, "archive_file").trim().is_empty(),
        "Укажите путь к архиву загрузок.",
        "Enter the download archive path.",
    );

    let mut chapters_supported = true;
    if !thumbnail_only {
        let preset_id = s("video_preset");
        let presets = config::video_presets();
        let preset = presets
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["id"] == preset_id);
        let preset_args = preset.and_then(|p| p["args"].as_array());
        let preset_format = |flag: &str| {
            preset_args.and_then(|args| {
                args.windows(2)
                    .find(|pair| pair[0] == flag)
                    .and_then(|pair| pair[1].as_str())
            })
        };
        let audio = b("audio_only") || preset_format("--audio-format").is_some();
        let custom_ext = s("custom_ext");
        let audio_format = s("audio_format");
        let format = if b("audio_only") {
            match audio_format.as_str() {
                "vorbis" => "ogg",
                other => other,
            }
        } else if preset_id == "custom" {
            if custom_ext.is_empty() {
                "mp4"
            } else {
                &custom_ext
            }
        } else {
            preset_format("--audio-format")
                .or_else(|| preset_format("--recode-video"))
                .unwrap_or("")
        };
        if b("audio_only") {
            check(
                [
                    "best", "aac", "alac", "flac", "m4a", "mp3", "ogg", "opus", "wav",
                ]
                .contains(&format),
                "Выберите поддерживаемый формат аудио.",
                "Choose a supported audio format.",
            );
            let quality = s("audio_quality");
            let numeric_quality = quality.strip_suffix(['k', 'K']).unwrap_or(&quality);
            check(
                quality.is_empty()
                    || (numeric_quality
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == '.')
                        && numeric_quality
                            .parse::<f64>()
                            .is_ok_and(|value| value.is_finite() && value >= 0.0)),
                "Укажите качество аудио от 0 до 10 или битрейт, например 192K.",
                "Enter audio quality from 0 to 10 or a bitrate such as 192K.",
            );
        } else {
            check(
                preset.is_some() || preset_id == "custom",
                "Неизвестный видеопрофиль.",
                "Unknown video preset.",
            );
            check(
                preset_id != "custom"
                    || [
                        "mp4", "mkv", "mov", "webm", "flv", "avi", "m4a", "mp3", "flac", "opus",
                        "wav", "aac", "ogg", "mka", "gif", "aiff", "alac", "vorbis",
                    ]
                    .contains(&format),
                "Выберите поддерживаемое расширение для своего профиля.",
                "Choose a supported output extension for the custom preset.",
            );
            check(
                preset_id != "custom" || shell_words::split(&s("custom_flags")).is_ok(),
                "Проверьте кавычки в параметрах FFmpeg.",
                "Check quoting in the custom FFmpeg flags.",
            );
            if !audio {
                let quality = s("quality");
                let fps = s("fps_limit");
                check(
                    quality.is_empty() || quality.parse::<u32>().is_ok_and(|value| value > 0),
                    "Выберите разрешение или укажите высоту видео в пикселях.",
                    "Choose a resolution or enter the video height in pixels.",
                );
                check(
                    fps.is_empty()
                        || (fps.chars().all(|c| c.is_ascii_digit() || c == '.')
                            && fps
                                .parse::<f64>()
                                .is_ok_and(|value| value.is_finite() && value > 0.0)),
                    "Ограничение FPS должно быть положительным числом.",
                    "The FPS limit must be a positive number.",
                );
                check(
                    ["", "auto", "av1", "h264", "vp9"].contains(&s("vcodec").as_str()),
                    "Выберите поддерживаемый видеокодек.",
                    "Choose a supported video codec.",
                );
            }
        }
        check(
            !b("embed_thumbnail")
                || [
                    "", "flac", "m4a", "m4v", "mka", "mkv", "mov", "mp3", "mp4", "opus", "aac",
                    "alac",
                ]
                .contains(&format),
            &format!(
                "Обложку нельзя встроить в {}. Отключите встраивание или смените формат.",
                format.to_uppercase()
            ),
            &format!(
                "Cannot embed a thumbnail in {}. Turn off thumbnail embedding or change the format.",
                format.to_uppercase()
            ),
        );
        check(
            b("subs_enabled") || !(b("auto_subs") || b("embed_subs")),
            "Включите скачивание субтитров, чтобы использовать автосубтитры или встраивание.",
            "Enable subtitle downloads to use automatic subtitles or subtitle embedding.",
        );
        check(
            !b("embed_subs")
                || ((!audio && ["", "mp4", "mkv", "mov", "webm", "mka", "m4a"].contains(&format))
                    || ["m4a", "alac"].contains(&format)),
            "В выбранный формат нельзя встроить субтитры. Сохраните их отдельным файлом или смените формат.",
            "This format cannot embed subtitles. Save them separately or change the format.",
        );
        check(
            ["", "off", "remove", "sponsors", "sponsors_promo", "mark"]
                .contains(&s("sponsorblock").as_str()),
            "Некорректный режим SponsorBlock.",
            "Invalid SponsorBlock mode.",
        );
        chapters_supported = !["wav", "ogg", "vorbis", "flac", "gif", "aiff"].contains(&format);
        check(
            chapters_supported
                || !(boolean(fields, "embed_chapters") || s("sponsorblock") == "mark"),
            &format!(
                "Формат {} не сохраняет главы. Отключите встраивание глав и отметки SponsorBlock или смените формат.",
                format.to_uppercase()
            ),
            &format!(
                "{} does not preserve chapters. Turn off chapter embedding and SponsorBlock markers or change the format.",
                format.to_uppercase()
            ),
        );
        check(
            s("sponsorblock") != "mark" || b("embed_chapters"),
            "Для отметок SponsorBlock включите встраивание глав.",
            "Enable chapter embedding to keep SponsorBlock markers.",
        );
        if uses_external(&options, cfg) {
            check(
                !b("embed_thumbnail") && !b("embed_subs"),
                "Отдельная конвертация FFmpeg теряет встроенные обложки и субтитры. Выберите встроенную обработку или снимите эти флажки.",
                "Separate FFmpeg conversion drops embedded thumbnails and subtitles. Use embedded processing or turn off those options.",
            );
            check(
                !b("split_chapters"),
                "При отдельной конвертации FFmpeg отключите разбивку по главам или выберите встроенную обработку.",
                "Turn off chapter splitting for separate FFmpeg conversion or use embedded processing.",
            );
            check(
                preset_id == "custom" || media::preset_pipeline(&preset_id, "").is_ok(),
                "Выбранный профиль доступен только со встроенной обработкой.",
                "This preset is only available with embedded processing.",
            );
        }
    }
    ensure!(problems.is_empty(), "{}", problems.join("\n"));
    if !chapters_supported {
        options["embed_chapters"] = json!(false);
    }
    Ok(options)
}

pub fn build(
    url: &str,
    fields: &Value,
    cfg: &Value,
    out_dir: &str,
    playlist: bool,
    thumbnail: Option<&str>,
) -> Result<Plan> {
    let parsed = reqwest::Url::parse(url).context("expected an HTTP(S) media URL")?;
    ensure!(
        ["http", "https"].contains(&parsed.scheme()) && parsed.host_str().is_some(),
        "expected an HTTP(S) media URL"
    );
    let options = checked_options(fields, cfg, thumbnail.is_some())?;
    let s = |key: &str| string(&options, key);
    let b = |key: &str| boolean(&options, key);
    let chunk_size = s("http_chunk_size");
    let preset_id = s("video_preset");
    let external = thumbnail.is_none() && uses_external(&options, cfg);
    let mut command = vec![
        "yt-dlp".into(),
        "--newline".into(),
        "--progress".into(),
        "--no-simulate".into(),
        "--no-color".into(),
        "--continue".into(),
        "--print".into(),
        "after_move:MEDIACLI_FILE=%(filepath)j".into(),
    ];
    if !chunk_size.is_empty() && chunk_size != "0" {
        command.extend(["--http-chunk-size".into(), chunk_size]);
    }
    command.push(if playlist {
        "--yes-playlist".into()
    } else {
        "--no-playlist".into()
    });
    command.extend([
        "--concurrent-fragments".into(),
        s("concurrent_fragments"),
        "--retries".into(),
        if s("retries").is_empty() {
            "10".into()
        } else {
            s("retries")
        },
        "--fragment-retries".into(),
        "10".into(),
    ]);
    for (key, flag) in [
        ("no_mtime", "--no-mtime"),
        ("windows_filenames", "--windows-filenames"),
        ("restrict_filenames", "--restrict-filenames"),
        ("force_overwrite", "--force-overwrites"),
        ("geobypass", "--geo-bypass"),
        ("live_start", "--live-from-start"),
        ("split_chapters", "--split-chapters"),
    ] {
        if b(key) && (thumbnail.is_none() || !["live_start", "split_chapters"].contains(&key)) {
            command.push(flag.into());
        }
    }
    if config::tool(cfg, "ffmpeg") != "ffmpeg" {
        command.extend(["--ffmpeg-location".into(), config::tool(cfg, "ffmpeg")]);
    }
    for (key, flag) in [
        ("video_password", "--video-password"),
        ("ratelimit", "--limit-rate"),
    ] {
        if !s(key).is_empty() {
            command.extend([flag.into(), s(key)]);
        }
    }
    if thumbnail.is_none() && !s("download_section").is_empty() {
        let section = s("download_section");
        command.extend([
            "--download-sections".into(),
            if section.starts_with('*') {
                section
            } else {
                format!("*{section}")
            },
        ]);
    }
    if b("use_archive") && thumbnail.is_none() {
        command.extend(["--download-archive".into(), string(cfg, "archive_file")]);
    }
    match s("cookies_mode").as_str() {
        "file" => {
            let file = s("cookies_file");
            command.extend([
                "--cookies".into(),
                media::text_path(&config::user_path(&file)),
            ]);
        }
        "browser" => {
            command.extend(["--cookies-from-browser".into(), s("cookies_browser")]);
        }
        "none" | "" => {}
        _ => anyhow::bail!("invalid cookies mode"),
    }
    match s("proxy_mode").as_str() {
        "custom" => {
            let proxy = s("proxy_url");
            command.extend(["--proxy".into(), proxy]);
        }
        "none" => command.extend(["--proxy".into(), String::new()]),
        "system" | "" => {}
        _ => anyhow::bail!("invalid proxy mode"),
    }
    if let Some(format) = thumbnail {
        ensure!(
            ["png", "jpg", "webp"].contains(&format),
            "unsupported thumbnail format"
        );
        command.extend([
            "--skip-download".into(),
            "--write-thumbnail".into(),
            "--convert-thumbnails".into(),
            format.into(),
        ]);
    } else if b("audio_only") {
        command.extend([
            "-x".into(),
            "--audio-format".into(),
            match s("audio_format").as_str() {
                "ogg" => "vorbis".into(),
                other => other.into(),
            },
            "--audio-quality".into(),
            if s("audio_quality").is_empty() {
                "0".into()
            } else {
                s("audio_quality")
            },
        ]);
    } else {
        command.extend([
            "-f".into(),
            if ["audio_mp3", "audio_flac"].contains(&preset_id.as_str()) {
                "ba/b".into()
            } else {
                format_expression(&s("quality"), &s("fps_limit"), &s("vcodec"))
            },
            "-S".into(),
            "res,ext:mp4:m4a:webm,codec:h264:vp9:av01".into(),
        ]);
        let id = &preset_id;
        if id == "default" && (b("embed_thumbnail") || b("embed_subs")) {
            // A single source file bypasses --merge-output-format.
            command.extend(["--remux-video".into(), "mp4>mp4/mov>mov/mkv".into()]);
        }
        if external {
            command.extend(["--merge-output-format".into(), "mp4".into()]);
        } else if id == "custom" {
            let ext = if s("custom_ext").is_empty() {
                "mp4".into()
            } else {
                s("custom_ext")
            };
            let flags = if s("custom_flags").is_empty() {
                "-c:v libx264 -crf 18 -c:a aac".into()
            } else {
                s("custom_flags")
            };
            shell_words::split(&flags).context("invalid custom FFmpeg flags")?;
            command.extend([
                "--recode-video".into(),
                ext,
                "--postprocessor-args".into(),
                format!("VideoConvertor+ffmpeg_o:{flags}"),
            ]);
        } else {
            let presets = config::video_presets();
            let preset = presets
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == *id)
                .context("unknown video preset")?;
            let args: Vec<String> = serde_json::from_value(preset["args"].clone())?;
            command.extend(args);
        }
    }
    for (key, flag) in [
        ("embed_metadata", "--embed-metadata"),
        ("embed_thumbnail", "--embed-thumbnail"),
        ("embed_chapters", "--embed-chapters"),
    ] {
        if b(key) && thumbnail.is_none() {
            command.push(flag.into());
        }
    }
    if thumbnail.is_none() && !b("embed_chapters") {
        // yt-dlp otherwise enables chapters implicitly with --embed-metadata.
        command.push("--no-embed-chapters".into());
    }
    if thumbnail.is_none() && b("write_extra") {
        command.extend(["--write-description".into(), "--write-thumbnail".into()]);
    }
    match if thumbnail.is_some() {
        String::new()
    } else {
        s("sponsorblock")
    }
    .as_str()
    {
        "remove" | "sponsors" | "sponsors_promo" => command.extend([
            "--sponsorblock-remove".into(),
            "sponsor,selfpromo,interaction".into(),
        ]),
        "mark" => command.extend(["--sponsorblock-mark".into(), "all".into()]),
        _ => {}
    }
    if thumbnail.is_none() && b("subs_enabled") {
        command.extend(["--write-subs".into(), "--sub-langs".into(), s("sub_langs")]);
        if b("auto_subs") {
            command.push("--write-auto-subs".into());
        }
        if b("embed_subs") {
            command.push("--embed-subs".into());
        }
    }
    let directory = config::user_path(if out_dir.is_empty() {
        cfg["download_dir"]
            .as_str()
            .context("download_dir must be a string")?
    } else {
        out_dir
    });
    let template = if s("output_template").is_empty() {
        if playlist {
            "%(playlist_title)s/%(playlist_index)03d - %(title)s.%(ext)s".into()
        } else {
            "%(title)s.%(ext)s".into()
        }
    } else {
        s("output_template")
    };
    ensure!(
        !Path::new(&template).is_absolute(),
        "output template must be relative to output directory"
    );
    command.extend([
        "-o".into(),
        media::text_path(&directory.join(template)),
        "--".into(),
        url.into(),
    ]);
    Ok(Plan {
        duration_seconds: 0.0,
        commands: vec![command],
        target: media::text_path(&directory),
        replacement: None,
        external: if external {
            Some(media::ExternalTranscode {
                preset: preset_id,
                fields: options.clone(),
                config: cfg.clone(),
            })
        } else {
            None
        },
    })
}
