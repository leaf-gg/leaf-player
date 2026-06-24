use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();


fn file_info(path: &str) -> (String, String) {
    let p = std::path::Path::new(path);

    let name = p
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let dir = p
        .parent()
        .unwrap_or(std::path::Path::new(""))
        .to_string_lossy()
        .to_string();

    (name, dir)
}

fn set_volume(player: &Rc<RefCell<Option<rodio::Sink>>>, volume: f32) {
    if let Some(ref sink) = *player.borrow() {
        sink.set_volume(volume);
    }
}

fn format_time(d: Duration) -> String {
    let total = d.as_secs();
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;

    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, mins, secs)
    } else {
        format!("{}:{:02}", mins, secs)
    }
}

fn find_cover(path: &str) -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(path);
    let dir = p.parent()?;

    let names = ["cover", "Cover", "folder", "Folder", "artwork", "Artwork"];
    let exts = ["jpg", "jpeg", "png", "webp"];

    for name in names {
        for ext in exts {
            let candidate = dir.join(format!("{}.{}", name, ext));
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    None
}

fn set_cover(ui: &AppWindow, path: &str) {
    if let Some(cover_path) = find_cover(path) {
        if let Ok(image) = slint::Image::load_from_path(&cover_path) {
            ui.set_cover_image(image);
            ui.set_cover_visible(true);
            return;
        }
    }

    ui.set_cover_visible(false);
}

fn reset_player(
    player: &Rc<RefCell<Option<rodio::Sink>>>,
    stream_holder: &Rc<RefCell<Option<rodio::OutputStream>>>,
    is_playing: &Rc<RefCell<bool>>,
    song_duration: &Rc<RefCell<Option<Duration>>>,
    playback_start: &Rc<RefCell<Option<Instant>>>,
    accumulated_pos: &Rc<RefCell<Duration>>,
    ui: &AppWindow,
) {
    if let Some(ref sink) = *player.borrow() {
        sink.stop();
    }

    *player.borrow_mut() = None;
    *stream_holder.borrow_mut() = None;
    *is_playing.borrow_mut() = false;
    *song_duration.borrow_mut() = None;
    *playback_start.borrow_mut() = None;
    *accumulated_pos.borrow_mut() = Duration::ZERO;

    reset_player_ui(ui);
}

fn reset_player_ui(
    ui: &AppWindow,
) {
    ui.set_status("Parado".into());
    ui.set_progress(0.0);
    ui.set_current_time("0:00".into());
    ui.set_total_time("0:00".into());
    ui.set_current_song("Nenhuma música".into());
    ui.set_current_dir("".into());
    ui.set_cover_visible(false);
}

fn play_music(
    path: String,
    player: Rc<RefCell<Option<rodio::Sink>>>,
    stream_holder: Rc<RefCell<Option<rodio::OutputStream>>>,
    is_playing: Rc<RefCell<bool>>,
    song_duration: Rc<RefCell<Option<Duration>>>,
    volume: f32,
    playback_start: Rc<RefCell<Option<Instant>>>,
    accumulated_pos: Rc<RefCell<Duration>>,
    ui: &AppWindow,
) -> Result<(), String> {
    use rodio::{Decoder, OutputStream, Sink, Source};
    use std::fs::File;
    use std::io::BufReader;

    let (stream, handle) = OutputStream::try_default()
        .map_err(|e| format!("OutputStream: {}", e))?;
    let sink = Sink::try_new(&handle)
        .map_err(|e| format!("Sink: {}", e))?;
    sink.set_volume(volume);

    let file = BufReader::new(
        File::open(&path).map_err(|e| format!("File({}): {}", path, e))?
    );
    let source = Decoder::new(file)
        .map_err(|e| format!("Decoder({}): {}", path, e))?;

    let duration = source.total_duration().unwrap_or(Duration::ZERO);
    *song_duration.borrow_mut() = Some(duration);

    if duration > Duration::ZERO {
        ui.set_total_time(format_time(duration).into());
    }

    sink.append(source);

    *accumulated_pos.borrow_mut() = Duration::ZERO;
    *playback_start.borrow_mut() = Some(Instant::now());

    *stream_holder.borrow_mut() = Some(stream);
    *player.borrow_mut() = Some(sink);
    *is_playing.borrow_mut() = true;

    Ok(())
}

fn play_track(
    ui: &AppWindow,
    path: String,
    player: Rc<RefCell<Option<rodio::Sink>>>,
    stream_holder: Rc<RefCell<Option<rodio::OutputStream>>>,
    is_playing: Rc<RefCell<bool>>,
    song_duration: Rc<RefCell<Option<Duration>>>,
    playback_start: Rc<RefCell<Option<Instant>>>,
    accumulated_pos: Rc<RefCell<Duration>>,
) {
    let (name, dir) = file_info(&path);

    ui.set_current_song(name.into());
    ui.set_current_dir(dir.into());
    ui.set_status("Tocando".into());
    ui.set_progress(0.0);
    ui.set_current_time("0:00".into());
    ui.set_total_time("0:00".into());

    set_cover(ui, &path);

    if let Err(e) = play_music(
        path,
        player.clone(),
        stream_holder.clone(),
        is_playing.clone(),
        song_duration.clone(),
        ui.get_volume(),
        playback_start.clone(),
        accumulated_pos.clone(),
        ui,
    ) {
        eprintln!("{}", e);
        reset_player(&player, &stream_holder, &is_playing, &song_duration, &playback_start, &accumulated_pos, ui);
    }
}

fn main() {
    let player = Rc::new(RefCell::new(None));
    let stream_holder = Rc::new(RefCell::new(None));
    let is_playing = Rc::new(RefCell::new(false));
    let playlist = Rc::new(RefCell::new(Vec::<String>::new()));
    let current_index = Rc::new(RefCell::new(0));
    let song_duration = Rc::new(RefCell::new(None));
    let repeat = Rc::new(RefCell::new(false));
    let shuffle = Rc::new(RefCell::new(false));
    let playback_start = Rc::new(RefCell::new(None));
    let accumulated_pos = Rc::new(RefCell::new(Duration::ZERO));

    let ui = AppWindow::new().unwrap();
    ui.set_current_song("Nenhuma música".into());
    ui.set_status("Parado".into());
    ui.set_volume(0.8);

    // OPEN FOLDER
    {
        let playlist = playlist.clone();
        let current_index = current_index.clone();
        let player = player.clone();
        let stream_holder = stream_holder.clone();
        let is_playing = is_playing.clone();
        let song_duration = song_duration.clone();
        let playback_start = playback_start.clone();
        let accumulated_pos = accumulated_pos.clone();
        let ui_handle = ui.as_weak();

        ui.on_open_file(move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                let ui = ui_handle.unwrap();

                reset_player(
                    &player,
                    &stream_holder,
                    &is_playing,
                    &song_duration,
                    &playback_start,
                    &accumulated_pos,
                    &ui,
                );

                playlist.borrow_mut().clear();
                *current_index.borrow_mut() = 0;

                for entry in std::fs::read_dir(folder).unwrap() {
                    let entry = entry.unwrap();
                    let path = entry.path();

                    if let Some(ext) = path.extension() {
                        if matches!(ext.to_str(), Some("mp3" | "flac" | "wav" | "ogg")) {
                            playlist
                                .borrow_mut()
                                .push(path.to_string_lossy().to_string());
                        }
                    }
                }

                if let Some(first) = playlist.borrow().first().cloned() {
                    play_track(
                        &ui,
                        first,
                        player.clone(),
                        stream_holder.clone(),
                        is_playing.clone(),
                        song_duration.clone(),
                        playback_start.clone(),
                        accumulated_pos.clone(),
                    );
                }
            }
        });
    }

    // PLAY / PAUSE
    {
        let player = player.clone();
        let is_playing = is_playing.clone();
        let playback_start = playback_start.clone();
        let accumulated_pos = accumulated_pos.clone();
        let ui_handle = ui.as_weak();

        ui.on_play(move || {
            let ui = ui_handle.unwrap();

            if let Some(ref sink) = *player.borrow() {
                if *is_playing.borrow() {
                    if let Some(start) = *playback_start.borrow() {
                        *accumulated_pos.borrow_mut() += start.elapsed();
                    }

                    *playback_start.borrow_mut() = None;
                    sink.pause();
                    *is_playing.borrow_mut() = false;
                    ui.set_status("Pausado".into());
                } else {
                    *playback_start.borrow_mut() = Some(Instant::now());
                    sink.play();
                    *is_playing.borrow_mut() = true;
                    ui.set_status("Tocando".into());
                }
            }
        });
    }

    // VOLUME
    {
        let player = player.clone();
        ui.on_volume_changed(move |value| {
            set_volume(&player, value);
        });
    }

    // NEXT
    {
        let playlist = playlist.clone();
        let current_index = current_index.clone();
        let player = player.clone();
        let stream_holder = stream_holder.clone();
        let is_playing = is_playing.clone();
        let song_duration = song_duration.clone();
        let playback_start = playback_start.clone();
        let accumulated_pos = accumulated_pos.clone();
        let ui_handle = ui.as_weak();

        ui.on_next(move || {
            let len = playlist.borrow().len();
            if len == 0 {
                return;
            }

            let next = (*current_index.borrow() + 1) % len;
            *current_index.borrow_mut() = next;

            if let Some(path) = playlist.borrow().get(next).cloned() {
                let ui = ui_handle.unwrap();

                play_track(
                    &ui,
                    path,
                    player.clone(),
                    stream_holder.clone(),
                    is_playing.clone(),
                    song_duration.clone(),
                    playback_start.clone(),
                    accumulated_pos.clone(),
                );
            }
        });
    }

    // PREVIOUS
    {
        let playlist = playlist.clone();
        let current_index = current_index.clone();
        let player = player.clone();
        let stream_holder = stream_holder.clone();
        let is_playing = is_playing.clone();
        let song_duration = song_duration.clone();
        let playback_start = playback_start.clone();
        let accumulated_pos = accumulated_pos.clone();
        let ui_handle = ui.as_weak();

        ui.on_previous(move || {
            let len = playlist.borrow().len();
            if len == 0 {
                return;
            }

            let prev = if *current_index.borrow() == 0 {
                len - 1
            } else {
                *current_index.borrow() - 1
            };

            *current_index.borrow_mut() = prev;

            if let Some(path) = playlist.borrow().get(prev).cloned() {
                let ui = ui_handle.unwrap();

                play_track(
                    &ui,
                    path,
                    player.clone(),
                    stream_holder.clone(),
                    is_playing.clone(),
                    song_duration.clone(),
                    playback_start.clone(),
                    accumulated_pos.clone(),
                );
            }
        });
    }

    // SEEK
    {
        let player = player.clone();
        let stream_holder = stream_holder.clone();
        let is_playing = is_playing.clone();
        let song_duration = song_duration.clone();
        let playback_start = playback_start.clone();
        let accumulated_pos = accumulated_pos.clone();
        let playlist = playlist.clone();
        let current_index = current_index.clone();
        let ui_handle = ui.as_weak();

        ui.on_seek(move |progress| {
            use rodio::{Decoder, OutputStream, Sink, Source};
            use std::fs::File;
            use std::io::BufReader;

            let path = {
                let list = playlist.borrow();
                let idx = *current_index.borrow();
                list.get(idx).cloned()
            };
            let Some(path) = path else { return };

            let total = match *song_duration.borrow() {
                Some(t) if t > Duration::ZERO => t,
                _ => return,
            };

            let target = Duration::from_secs_f32(total.as_secs_f32() * progress.clamp(0.0, 1.0));

            let Ok((new_stream, handle)) = OutputStream::try_default() else { return };
            let Ok(new_sink) = Sink::try_new(&handle) else { return };

            let Ok(file) = File::open(&path) else { return };
            let Ok(source) = Decoder::new(BufReader::new(file)) else { return };
            let skipped = source.skip_duration(target);
            new_sink.append(skipped);

            if let Some(ref old_sink) = *player.borrow() {
                new_sink.set_volume(old_sink.volume());
            }

            *stream_holder.borrow_mut() = Some(new_stream);
            *player.borrow_mut() = Some(new_sink);

            *accumulated_pos.borrow_mut() = target;
            *playback_start.borrow_mut() = Some(Instant::now());
            *is_playing.borrow_mut() = true;

            if let Some(ui) = ui_handle.upgrade() {
                ui.set_status("Tocando".into());
            }
        });
    }

    // SHUFFLE
    {
        let shuffle = shuffle.clone();
        let ui_handle = ui.as_weak();

        ui.on_toggle_shuffle(move || {
            let value = !*shuffle.borrow();
            *shuffle.borrow_mut() = value;

            let ui = ui_handle.unwrap();
            ui.set_shuffle(value);
        });
    }

    // REPEAT
    {
        let repeat = repeat.clone();
        let ui_handle = ui.as_weak();

        ui.on_toggle_repeat(move || {
            let value = !*repeat.borrow();
            *repeat.borrow_mut() = value;

            let ui = ui_handle.unwrap();
            ui.set_repeat(value);
        });
    }

    // TIMER
    let playlist_timer = playlist.clone();
    let current_index_timer = current_index.clone();
    let player_timer = player.clone();
    let stream_holder_timer = stream_holder.clone();
    let is_playing_timer = is_playing.clone();
    let song_duration_timer = song_duration.clone();
    let repeat_timer = repeat.clone();
    let playback_start_timer = playback_start.clone();
    let accumulated_pos_timer = accumulated_pos.clone();
    let ui_weak_timer = ui.as_weak();

    let timer = slint::Timer::default();

    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(200),
        move || {
            let total = match *song_duration_timer.borrow() {
                Some(t) => t,
                None => return,
            };

            let pos = {
                let acc = *accumulated_pos_timer.borrow();

                let raw = if let Some(start) = *playback_start_timer.borrow() {
                    acc + start.elapsed()
                } else {
                    acc
                };

                if total > Duration::ZERO {
                    raw.min(total)
                } else {
                    raw
                }
            };

            let ui = ui_weak_timer.unwrap();

            ui.set_current_time(format_time(pos).into());

            if total > Duration::ZERO {
                ui.set_total_time(format_time(total).into());
            }

            if total > Duration::ZERO {
                let progress = (pos.as_secs_f32() / total.as_secs_f32()).clamp(0.0, 1.0);
                ui.set_progress(progress);
            }

            if total > Duration::ZERO && pos >= total && *is_playing_timer.borrow() {
                let len = playlist_timer.borrow().len();
                if len == 0 {
                    return;
                }

                let next = if *repeat_timer.borrow() {
                    *current_index_timer.borrow()
                } else {
                    (*current_index_timer.borrow() + 1) % len
                };

                *current_index_timer.borrow_mut() = next;

                if let Some(path) = playlist_timer.borrow().get(next).cloned() {
                    play_track(
                        &ui,
                        path,
                        player_timer.clone(),
                        stream_holder_timer.clone(),
                        is_playing_timer.clone(),
                        song_duration_timer.clone(),
                        playback_start_timer.clone(),
                        accumulated_pos_timer.clone(),
                    );
                }
            }
        },
    );

    ui.run().unwrap();
}