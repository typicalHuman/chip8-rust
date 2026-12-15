// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

use crate::constants::{
    BACKGROUND_COLOR, DISPLAY_HEIGHT, DISPLAY_WIDTH, FOREGROUND_COLOR, MEMORY_SIZE, SCALING,
    START_PC_VALUE, VARIABLE_REGISTERS_SIZE, WIDTH,
};

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

pub struct Emulator {
    pub program_counter: u16,
    pub display: [[u8; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
    pub stack: Vec<u16>,
    pub index_register: u16,
    pub memory: [u8; MEMORY_SIZE],
    pub variable_registers: [u8; 16],
    pub keypad: [bool; 16],
    pub delay_timer: u8,
    pub sound_timer: u8,
    pub is_sound_playing: bool
}

impl Emulator {
    /// Create a new `Emulator` instance that can draw a moving box.
    pub fn new(rom: Vec<u8>) -> Self {
        let mut _memory: [u8; MEMORY_SIZE] = [0; MEMORY_SIZE];
        let mut counter = 0;
        for font_sprite in FONT {
            _memory[counter] = font_sprite;
            counter += 1;
        }
        let mut counter = 0;
        for rom_code in rom {
            _memory[counter + (START_PC_VALUE as usize)] = rom_code;
            counter += 1;
        }
        Self {
            program_counter: START_PC_VALUE,
            stack: Vec::new(),
            index_register: 0,
            display: [[0; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
            memory: _memory.clone(),
            variable_registers: [0; VARIABLE_REGISTERS_SIZE],
            keypad: [false; 16],
            delay_timer: 0,
            sound_timer: 0,
            is_sound_playing: false
        } // Emulator creation
    }

    /// Draw the `Emulator` state to the frame buffer.
    ///
    /// Assumes the default texture format: `wgpu::TextureFormat::Rgba8UnormSrgb`
    pub fn draw(&self, frame: &mut [u8]) {
        for (i, pixel) in frame.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x: i16 = (i % WIDTH as usize) as i16;
            let y = (i / WIDTH as usize) as i16;

            let mut rgba = BACKGROUND_COLOR;
            if self.display[(y as usize) / SCALING][(x as usize) / SCALING] == 1 {
                rgba = FOREGROUND_COLOR;
            }

            pixel.copy_from_slice(&rgba);
        }
    }
}
