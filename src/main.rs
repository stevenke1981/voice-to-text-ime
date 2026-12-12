#![windows_subsystem = "windows"]
mod audio;
mod autostart;
mod gui;
mod state;
mod tray;
mod whisper;

use crate::state::{AppEvent, Mode};
use anyhow::Result;
use crossbeam_channel::unbounded;
use enigo::{Enigo, KeyboardControllable};
use rdev::{listen, EventType, Key};
use std::sync::{Arc, Mutex};
use std::thread;

fn key_matches_hotkey(key: &Key, hotkey: &str) -> bool {
    match hotkey {
        "alt" => matches!(key, Key::Alt | Key::AltGr),
        "f1" => matches!(key, Key::F1),
        "f2" => matches!(key, Key::F2),
        "f3" => matches!(key, Key::F3),
        "f4" => matches!(key, Key::F4),
        "f5" => matches!(key, Key::F5),
        "f6" => matches!(key, Key::F6),
        "f7" => matches!(key, Key::F7),
        "f8" => matches!(key, Key::F8),
        "f9" => matches!(key, Key::F9),
        "f10" => matches!(key, Key::F10),
        "f11" => matches!(key, Key::F11),
        "f12" => matches!(key, Key::F12),
        _ => false,
    }
}

fn main() -> Result<()> {
    let (gui_tx, gui_rx) = unbounded::<AppEvent>();
    let (engine_tx, engine_rx) = unbounded::<AppEvent>();

    let initial_config = state::load_config();
    let gui_config = initial_config.clone();
    let mode = Arc::new(Mutex::new(initial_config.mode));
    let hotkey = Arc::new(Mutex::new(initial_config.hotkey.clone()));

    // ── Keyboard listener ──────────────────────────────────────────────────
    let engine_tx_kb = engine_tx.clone();
    let mode_kb = Arc::clone(&mode);
    let hotkey_kb = Arc::clone(&hotkey);
    thread::spawn(move || {
        let mut ctrl = false;
        let mut alt_down = false;
        let mut key_down = false;
        let mut recording = false;

        listen(move |event| {
            let hk = hotkey_kb.lock().unwrap().clone();
            match event.event_type {
                EventType::KeyPress(Key::ControlLeft) | EventType::KeyPress(Key::ControlRight) => {
                    ctrl = true;
                }
                EventType::KeyRelease(Key::ControlLeft)
                | EventType::KeyRelease(Key::ControlRight) => {
                    ctrl = false;
                }
                EventType::KeyPress(Key::Alt) | EventType::KeyPress(Key::AltGr) => {
                    alt_down = true;
                    if !key_down && !ctrl && hk == "alt" {
                        key_down = true;
                        let m = *mode_kb.lock().unwrap();
                        match m {
                            Mode::HoldToTalk => {
                                recording = true;
                                let _ = engine_tx_kb.send(AppEvent::StartRecording);
                            }
                            Mode::Toggle => {
                                recording = !recording;
                                let _ = engine_tx_kb.send(if recording {
                                    AppEvent::StartRecording
                                } else {
                                    AppEvent::StopRecording
                                });
                            }
                        }
                    }
                }
                EventType::KeyRelease(Key::Alt) | EventType::KeyRelease(Key::AltGr) => {
                    alt_down = false;
                    if hk == "alt" {
                        key_down = false;
                        if *mode_kb.lock().unwrap() == Mode::HoldToTalk && recording {
                            recording = false;
                            let _ = engine_tx_kb.send(AppEvent::StopRecording);
                        }
                    }
                }
                // F1-F12 hotkey (not Alt)
                EventType::KeyPress(ref key)
                    if !ctrl && !alt_down && key_matches_hotkey(key, &hk) && hk != "alt" =>
                {
                    if !key_down {
                        key_down = true;
                        let m = *mode_kb.lock().unwrap();
                        match m {
                            Mode::HoldToTalk => {
                                recording = true;
                                let _ = engine_tx_kb.send(AppEvent::StartRecording);
                            }
                            Mode::Toggle => {
                                recording = !recording;
                                let _ = engine_tx_kb.send(if recording {
                                    AppEvent::StartRecording
                                } else {
                                    AppEvent::StopRecording
                                });
                            }
                        }
                    }
                }
                EventType::KeyRelease(ref key) if key_matches_hotkey(key, &hk) && hk != "alt" => {
                    key_down = false;
                    if *mode_kb.lock().unwrap() == Mode::HoldToTalk && recording {
                        recording = false;
                        let _ = engine_tx_kb.send(AppEvent::StopRecording);
                    }
                }
                // Ctrl+Alt+M mode switch
                EventType::KeyPress(Key::KeyM) if ctrl && alt_down => {
                    let mut m = mode_kb.lock().unwrap();
                    *m = if *m == Mode::HoldToTalk {
                        Mode::Toggle
                    } else {
                        Mode::HoldToTalk
                    };
                }
                _ => {}
            }
        })
        .expect("無法啟動全域監聽");
    });

    // ── Engine ────────────────────────────────────────────────────────────
    let gui_tx_eng = gui_tx.clone();
    let mode_eng = Arc::clone(&mode);
    let hotkey_eng = Arc::clone(&hotkey);
    thread::spawn(move || -> Result<()> {
        let mut recorder = audio::AudioRecorder::new()?;
        let mut engine =
            match whisper::WhisperEngine::new(&initial_config.model_size, &initial_config.language)
            {
                Ok(e) => e,
                Err(e) => {
                    let _ = gui_tx_eng.send(AppEvent::StatusChanged(format!("模型載入失敗: {e}")));
                    return Ok(());
                }
            };
        let mut enigo = Enigo::new();
        let mut cfg = initial_config;

        while let Ok(event) = engine_rx.recv() {
            match event {
                AppEvent::UpdateConfig(new_cfg) => {
                    *mode_eng.lock().unwrap() = new_cfg.mode;
                    *hotkey_eng.lock().unwrap() = new_cfg.hotkey.clone();
                    if new_cfg.model_size != cfg.model_size {
                        let _ =
                            gui_tx_eng.send(AppEvent::StatusChanged("載入新模型中...".to_string()));
                        match whisper::WhisperEngine::new(&new_cfg.model_size, &new_cfg.language) {
                            Ok(e) => {
                                engine = e;
                                let _ = gui_tx_eng
                                    .send(AppEvent::StatusChanged("模型載入完成".to_string()));
                            }
                            Err(e) => {
                                let _ = gui_tx_eng
                                    .send(AppEvent::StatusChanged(format!("模型切換失敗: {e}")));
                            }
                        }
                    } else {
                        engine.language = new_cfg.language.clone();
                    }
                    cfg = new_cfg;
                }
                AppEvent::StartRecording => {
                    let _ = gui_tx_eng.send(AppEvent::StartRecording);
                    if let Err(e) = recorder.start_recording() {
                        let _ = gui_tx_eng.send(AppEvent::StatusChanged(format!("錄音失敗: {e}")));
                    }
                }
                AppEvent::StopRecording => {
                    let _ = gui_tx_eng.send(AppEvent::StopRecording);
                    let audio = recorder.stop_recording();
                    match engine.transcribe(&audio) {
                        Ok(text) => {
                            let t = text.trim().to_string();
                            if !t.is_empty() {
                                enigo.key_sequence(&t);
                            }
                            let _ = gui_tx_eng.send(AppEvent::TranscriptionResult(t));
                        }
                        Err(e) => {
                            let _ =
                                gui_tx_eng.send(AppEvent::StatusChanged(format!("辨識錯誤: {e}")));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(())
    });

    // ── GUI ───────────────────────────────────────────────────────────────
    let tray = tray::setup_tray();
    gui::run_gui(gui_config, gui_rx, engine_tx, gui_tx.clone(), tray)?;

    Ok(())
}
