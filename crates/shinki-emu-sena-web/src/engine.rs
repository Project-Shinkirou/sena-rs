// SPDX-License-Identifier: MPL-2.0
//! Worker-owned PAL VM. The Manager pumps the clock and consumes Kira PCM.
use super::RUN;
use pal_vm::{runtime::RuntimeStatus, Engine, EngineConfig, InputEvent, MouseButton, PalEvent};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = senaPresent)]
    fn present(data: &[u8], width: u32, height: u32) -> Result<(), JsValue>;
}

pub struct WebEngine {
    vm: Engine,
    viewport: (u32, u32),
    logical: (u32, u32),
    last: Option<f64>,
    closed: bool,
}

impl WebEngine {
    pub fn new(width: u32, height: u32) -> Result<Self, JsValue> {
        let mut vm = Engine::new(EngineConfig {
            game_root: Some(".".into()),
            ..Default::default()
        })
        .map_err(|e| JsValue::from_str(&format!("PAL boot: {e:#}")))?;
        if !vm.audio().is_enabled() {
            return Err("Kira host mixer unavailable".into());
        }
        let logical = vm.window_size_from_config(width, height);
        vm.handle_event(PalEvent::Resized {
            width: logical.0,
            height: logical.1,
        });
        Ok(Self {
            vm,
            viewport: (width, height),
            logical,
            last: None,
            closed: false,
        })
    }
    pub fn step(&mut self, now: f64) -> Result<(), JsValue> {
        if self.closed {
            return Ok(());
        }
        let elapsed = self
            .last
            .replace(now)
            .map_or(16, |last| (now - last).clamp(1., 100.) as u64);
        self.vm.handle_event(PalEvent::RedrawRequested);
        let frame = self
            .vm
            .update_with_delta(std::time::Duration::from_millis(elapsed))
            .map_err(|e| JsValue::from_str(&format!("PAL step: {e:#}")))?;
        match &frame.runtime_status {
            RuntimeStatus::Faulted { .. } | RuntimeStatus::UnsupportedCommand { .. } => {
                return Err(frame.runtime_status.to_string().into())
            }
            RuntimeStatus::Halted { .. } => self.closed = true,
            _ => {}
        }
        self.logical = (frame.scene.logical_width, frame.scene.logical_height);
        let rgba = pal_vm::scene::rasterize_scene_rgba(&frame.scene);
        present(&rgba, self.logical.0, self.logical.1)?;
        self.vm.input_begin_frame();
        Ok(())
    }
    pub fn resize(&mut self, w: u32, h: u32) -> Result<(), JsValue> {
        self.viewport = (w, h);
        Ok(())
    }
    pub fn input(
        &mut self,
        kind: u32,
        x: f32,
        y: f32,
        code: i32,
        value: f32,
    ) -> Result<(), JsValue> {
        if matches!(kind, 1..=3) {
            let (w, h) = self.viewport;
            self.vm
                .handle_event(PalEvent::Input(InputEvent::CursorMoved {
                    x: x as f64 * self.logical.0 as f64 / w as f64,
                    y: y as f64 * self.logical.1 as f64 / h as f64,
                }));
        }
        let event = match kind {
            1 => return Ok(()),
            2 | 3 => InputEvent::MouseInput {
                button: match code {
                    2 => MouseButton::Right,
                    3 => MouseButton::Middle,
                    _ => MouseButton::Left,
                },
                pressed: kind == 2,
            },
            4 | 5 => {
                let name = match code {
                    13 => "Enter",
                    27 => "Escape",
                    32 => "Space",
                    9 => "Tab",
                    16 => "Shift",
                    17 => "Control",
                    18 => "Alt",
                    37 => "ArrowLeft",
                    38 => "ArrowUp",
                    39 => "ArrowRight",
                    40 => "ArrowDown",
                    48..=57 | 65..=90 => &char::from(code as u8).to_string(),
                    _ => return Ok(()),
                };
                InputEvent::Keyboard {
                    key_name: name.into(),
                    pressed: kind == 4,
                }
            }
            6 => InputEvent::MouseWheel {
                delta_x: 0.,
                delta_y: value,
            },
            7 => {
                self.vm.clear_input();
                return Ok(());
            }
            _ => return Err("unknown input".into()),
        };
        self.vm.handle_event(PalEvent::Input(event));
        Ok(())
    }
    pub fn pause(&mut self, paused: u32) -> Result<(), JsValue> {
        self.last = None;
        self.vm.clear_input();
        self.vm.handle_event(PalEvent::Focused {
            focused: paused == 0,
        });
        Ok(())
    }
    pub fn request_close(&mut self) -> Result<(), JsValue> {
        self.vm.handle_event(PalEvent::CloseRequested);
        self.closed = true;
        Ok(())
    }
    pub fn take_closed(&mut self) -> bool {
        std::mem::take(&mut self.closed)
    }
}

#[wasm_bindgen(js_name = renderAudio)]
pub fn render_audio(out: &mut [f32]) {
    out.fill(0.);
    if out.len() > 32768 || out.len() % 2 != 0 {
        return;
    }
    RUN.with_borrow(|slot| {
        if let Some(run) = slot
            .as_ref()
            .filter(|r| r.status == shinki_emu_abi::SESSION_RUNNING)
        {
            let mut pcm = vec![0i16; out.len()];
            run.engine.vm.audio().host_sink().render_i16(&mut pcm);
            for (sample, value) in out.iter_mut().zip(pcm) {
                *sample = value as f32 / 32768.;
            }
        }
    })
}
