// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

use std::{collections::HashMap, sync::LazyLock};

use winit::keyboard::KeyCode;

// Original size 64x32, scaled it x10
pub const SCALING: usize = 10;
pub const DISPLAY_WIDTH: usize = 64;
pub const DISPLAY_HEIGHT: usize = 32;
pub const WIDTH: usize = DISPLAY_WIDTH * SCALING;
pub const HEIGHT: usize = DISPLAY_HEIGHT * SCALING;

pub const START_PC_VALUE: u16 = 0x200;
pub const PC_STEP: u16 = 2;

pub const BACKGROUND_COLOR: [u8; 4] = [0x00, 0x00, 0x00, 0xff];
pub const FOREGROUND_COLOR: [u8; 4] = [0x00, 0xff, 0x00, 0xff];
pub const MEMORY_SIZE: usize = 4096;
pub const VARIABLE_REGISTERS_SIZE: usize = 16;
pub const SOUND_TIMER_MULTIPLIER: u32 = 16; // technicall it's 16.666..7 (1000/60)
pub const BEEP_HZ: u32 = 440;

// indexes of keys for chip8, lined up in a way so it will be easier to use on regular keyboard
pub static KEY_CONTROLS: LazyLock<HashMap<KeyCode, usize>> = LazyLock::new(|| {
    let mut map = HashMap::new();
    map.insert(KeyCode::Digit1, 1);
    map.insert(KeyCode::Digit2, 2);
    map.insert(KeyCode::Digit3, 3);
    map.insert(KeyCode::Digit4, 12);
    map.insert(KeyCode::KeyQ, 4);
    map.insert(KeyCode::KeyW, 5);
    map.insert(KeyCode::KeyE, 6);
    map.insert(KeyCode::KeyR, 13);
    map.insert(KeyCode::KeyA, 7);
    map.insert(KeyCode::KeyS, 8);
    map.insert(KeyCode::KeyD, 9);
    map.insert(KeyCode::KeyF, 14);
    map.insert(KeyCode::KeyZ, 10);
    map.insert(KeyCode::KeyX, 0);
    map.insert(KeyCode::KeyC, 11);
    map.insert(KeyCode::KeyV, 15);

    map
});
