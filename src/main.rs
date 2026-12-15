// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

mod constants;
mod emulator;
mod opcodes;
mod rom;
mod util;

use std::sync::{Arc, mpsc};
use std::time::Duration;

use crate::constants::{BEEP_HZ, HEIGHT, KEY_CONTROLS, SOUND_TIMER_MULTIPLIER, WIDTH};
use crate::emulator::Emulator;
use crate::rom::run_rom;
use crate::util::{async_beep, log_error};

use pixels::{Pixels, SurfaceTexture};
use std::fs;
use tokio::runtime::Runtime;
use tokio::time;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};
use winit_input_helper::WinitInputHelper;

enum AppMessage {
    Tick,
}

struct App {
    rt: Runtime,
    window: Option<Arc<Window>>,
    rx: mpsc::Receiver<AppMessage>,
    input: Option<WinitInputHelper>,
    pixels: Option<Pixels<'static>>,
    emulator: Option<Emulator>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let rom: Vec<u8> = fs::read("roms/dinorun.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/1-chip8-logo.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/2-ibm-logo.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/3-corax+.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/4-flags.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/5-quirks.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/6-keypad.ch8").expect("Failed to read ROM");
            //let rom: Vec<u8> = fs::read("roms/7-beep.ch8").expect("Failed to read ROM");
            env_logger::init();
            self.input = Some(WinitInputHelper::new());
            let _window = {
                // physical size = size including screen scaling (DPI)
                // logical size = size without including screen scaling
                let size = PhysicalSize::new(WIDTH as f64, HEIGHT as f64);
                Arc::new(
                    event_loop
                        .create_window(
                            Window::default_attributes()
                                .with_title("chip8-rust")
                                .with_inner_size(size)
                                .with_min_inner_size(size),
                        )
                        .unwrap(),
                )
            };

            self.pixels = Some({
                let window_size = _window.inner_size();
                let surface_texture =
                    SurfaceTexture::new(window_size.width, window_size.height, _window.clone());
                Pixels::new(WIDTH as u32, HEIGHT as u32, surface_texture)
                    .expect("Pixels initialization failed")
            });
            self.window = Some(_window);
            self.emulator = Some(Emulator::new(rom.clone()));
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        window_event: WindowEvent,
    ) {
        if let Some(pixels) = self.pixels.as_mut() {
            if let Some(emulator) = self.emulator.as_mut() {
                while let Ok(msg) = self.rx.try_recv() {
                    match msg {
                        AppMessage::Tick => {
                            if emulator.delay_timer > 0 {
                                emulator.delay_timer -= 1;
                            }
                            if emulator.sound_timer > 0 {
                                emulator.sound_timer -= 1;
                                if !emulator.is_sound_playing {
                                    let beep_time = (emulator.sound_timer.clone() as u32)
                                        * SOUND_TIMER_MULTIPLIER;
                                    self.rt.spawn(async move {
                                        let _ = async_beep(BEEP_HZ, beep_time).await;
                                    });
                                }
                                emulator.is_sound_playing = true;
                            } else {
                                emulator.is_sound_playing = false;
                            }
                        }
                    }
                }

                if let Some(input) = self.input.as_mut() {
                    // Handle input events
                    if input.process_window_event(&window_event) {
                        // Close events

                        if input.key_pressed(KeyCode::Escape) || input.close_requested() {
                            event_loop.exit();
                            return;
                        }
                        // Resize the window
                        if let Some(size) = input.window_resized()
                            && size.width > 0
                            && size.height > 0
                            && let Err(err) = pixels.resize_surface(size.width, size.height)
                        {
                            log_error("pixels.resize_surface", err);
                            event_loop.exit();
                            return;
                        }
                    }
                }
                match window_event {
                    WindowEvent::KeyboardInput {
                        event:
                            KeyEvent {
                                physical_key: PhysicalKey::Code(key),
                                state,
                                ..
                            },
                        ..
                    } => {
                        let pressed = state == ElementState::Pressed;
                        if let Some(&value) = KEY_CONTROLS.get(&key) {
                            emulator.keypad[value] = pressed;
                        }
                    }
                    _ => {} // Handle other events
                }
                // Draw the current frame
                if window_event == WindowEvent::RedrawRequested {
                    emulator.draw(pixels.frame_mut());

                    if let Err(err) = pixels.render() {
                        log_error("pixels.render", err);
                        event_loop.exit();
                        return;
                    }
                    // Update internal state and request a redraw
                    run_rom(emulator, 20); // steps counter is basically the speed of execution
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rt = Runtime::new()?;
    let (tx, rx) = mpsc::channel();

    rt.spawn(async move {
        let mut ticker = time::interval(Duration::from_secs_f64(1.0 / 60.0)); // 60 hz
        ticker.set_missed_tick_behavior(time::MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;
            if tx.send(AppMessage::Tick).is_err() {
                break;
            }
        }
    });

    let event_loop = EventLoop::new()?;
    let mut app = App {
        window: None,
        emulator: None,
        pixels: None,
        input: None,
        rx,
        rt,
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}
