// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

use crate::constants::{DISPLAY_HEIGHT, DISPLAY_WIDTH, MEMORY_SIZE, PC_STEP};
use rand::Rng;

//00E0 - Clear screen
pub fn clear_screen(display: &mut [[u8; DISPLAY_WIDTH]; DISPLAY_HEIGHT]) {
    for y in 0..DISPLAY_HEIGHT {
        for x in 0..DISPLAY_WIDTH {
            display[y][x] = 0;
        }
    }
}
// 00EE - return  subroutine
pub fn exit_subroutine(program_counter: &mut u16, stack: &mut Vec<u16>) {
    let return_address = stack.pop().expect("[exit_subroutine] Stack pop failed");
    *program_counter = return_address;
}

// 1NNN - Jump
pub fn jump(program_counter: &mut u16, nnn: u16) {
    *program_counter = nnn;
}

// 2NNN - call subroutine
pub fn call_subroutine(program_counter: &mut u16, stack: &mut Vec<u16>, nnn: u16) {
    stack.push(*program_counter);
    *program_counter = nnn - PC_STEP; // - PC_STEP to account skip in this cycle
}

// 3XNN - skip if Vx equals NN
pub fn skip_if_equal(
    program_counter: &mut u16,
    variable_registers: &mut [u8; 16],
    x: usize,
    nn: u8,
) {
    if variable_registers[x] == nn {
        *program_counter += PC_STEP;
    }
}
// 4XNN - skip if Vx not equal NN
pub fn skip_if_not_equal(
    program_counter: &mut u16,
    variable_registers: &mut [u8; 16],
    x: usize,
    nn: u8,
) {
    if variable_registers[x] != nn {
        *program_counter += PC_STEP;
    }
}

// 5XY0 if vx != vy then
pub fn skip_if_equal_xy(
    program_counter: &mut u16,
    variable_registers: &mut [u8; 16],
    x: usize,
    y: usize,
) {
    if variable_registers[x] == variable_registers[y] {
        *program_counter += PC_STEP;
    }
}

// 6XNN - Set register
pub fn set_register(variable_registers: &mut [u8; 16], x: usize, nn: u8) {
    variable_registers[x] = nn;
}
// 7XNN - add immediate
pub fn add_immediate(variable_registers: &mut [u8; 16], x: usize, nn: u8) {
    variable_registers[x] = variable_registers[x].wrapping_add(nn); // to support overflow
}

// 8XY0 - make equal
pub fn make_equal_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    variable_registers[x] = variable_registers[y];
}

// 8XY1 - bitwise or
pub fn bitwise_or_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    variable_registers[x] |= variable_registers[y];
}

// 8XY2 - bitwise and
pub fn bitwise_and_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    variable_registers[x] &= variable_registers[y];
}

// 8XY3 - bitwise XOR
pub fn bitwise_xor_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    variable_registers[x] ^= variable_registers[y];
}
// 8XY4 - add xy (vf = 1 on carry)
pub fn add_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    let (result, cary) = variable_registers[x].overflowing_add(variable_registers[y]);

    variable_registers[x] = result;
    if cary {
        variable_registers[0xf] = 1;
    } else {
        variable_registers[0xf] = 0;
    }
}

// 8XY5 - sub xy (vf = 0 on borrow)
pub fn sub_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    let (result, cary) = variable_registers[x].overflowing_sub(variable_registers[y]);

    variable_registers[x] = result;
    if !cary {
        variable_registers[0xf] = 1;
    } else {
        variable_registers[0xf] = 0;
    }
}

// 8XY6 - vx >>= vy vf = old least significant bit
pub fn right_shift_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    let lsb = &variable_registers[y] & 1; // least significant bit

    variable_registers[x] = variable_registers[y].wrapping_shr(1); // different versions shift by different value, by default it's always 1
    if lsb > 0 {
        variable_registers[0xf] = 1;
    } else {
        variable_registers[0xF] = 0;
    }
}

// 8XY7 - sub xy (vf = 0 on borrow)
pub fn sub_yx(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    let (result, cary) = variable_registers[y].overflowing_sub(variable_registers[x]);

    variable_registers[x] = result;
    if !cary {
        variable_registers[0xf] = 1;
    } else {
        variable_registers[0xf] = 0;
    }
}

// 8XYE - vx <<= vy vf = old most significant bit
pub fn left_shift_xy(variable_registers: &mut [u8; 16], x: usize, y: usize) {
    let msb = (variable_registers[y] >> 7) & 1; // most significant bit

    variable_registers[x] = variable_registers[y].wrapping_shl(1); // different versions shift by different value, by default it's always 1
    if msb > 0 {
        variable_registers[0xf] = 1;
    } else {
        variable_registers[0xF] = 0;
    }
}

// 9XY0 - skip if Vx not equal Vy
pub fn skip_if_not_equal_xy(
    program_counter: &mut u16,
    variable_registers: &mut [u8; 16],
    x: usize,
    y: usize,
) {
    if variable_registers[x] != variable_registers[y] {
        *program_counter += PC_STEP;
    }
}

// ANNN - set index register
pub fn set_index_register(index_register: &mut u16, i: u16) {
    *index_register = i;
}

// BNNN - Jump to address NNN + v0
pub fn jump0(program_counter: &mut u16, variable_registers: [u8; 16], nnn: u16) {
    *program_counter = nnn + variable_registers[0] as u16;
}

// CXNN Random number 0-255 AND NN
pub fn random(variable_registers: &mut [u8; 16], x: usize, nn: u8) {
    let mut rng: rand::prelude::ThreadRng = rand::rng();
    let random_number: u8 = rng.random();
    variable_registers[x] = random_number & nn;
}

// DXYN - Draw, vf = 1 on collision
pub fn draw(
    rom: [u8; MEMORY_SIZE],
    display: &mut [[u8; DISPLAY_WIDTH]; DISPLAY_HEIGHT],
    variable_registers: &mut [u8; 16],
    index_register: u16,
    x: usize,
    y: usize,
    n: u8,
) {
    let x_coord = variable_registers[x];
    let mut y_coord: u8 = variable_registers[y];
    //let sprite_index_start = (index_register - START_PC_VALUE) as usize;
    let sprite_index_start = index_register as usize;
    for i in 0..n {
        let sprite_in_memory = rom[sprite_index_start + (i as usize)];
        // here we convert byte into 8 bits (11001111) to determine if pixel is active or not
        let bits: [u8; 8] = std::array::from_fn(|i| (sprite_in_memory >> (7 - i)) & 1);
        for k in 0..bits.len() {
            let x_index = x_coord as usize + k;
            if x_index < DISPLAY_WIDTH && (y_coord as usize) < DISPLAY_HEIGHT {
                if display[y_coord as usize][x_index] == 1 && bits[k] == 1 {
                    variable_registers[0xF] = 1;
                }
                display[y_coord as usize][x_index] ^= bits[k];
            }
        }
        y_coord += 1;
    }
}

// EX9E if vx -key then Is a key not pressed?
pub fn skip_if_key_pressed(
    variable_registers: [u8; 16],
    keypad: [bool; 16],
    program_counter: &mut u16,
    x: usize,
) {
    let key_pressed = keypad[variable_registers[x] as usize];
    if key_pressed {
        *program_counter += PC_STEP;
    }
}

// EXA1 if vx key then Is a key pressed?
pub fn skip_if_key_not_pressed(
    variable_registers: [u8; 16],
    keypad: [bool; 16],
    program_counter: &mut u16,
    x: usize,
) {
    let key_pressed: bool = keypad[variable_registers[x] as usize];
    if !key_pressed {
        *program_counter += PC_STEP;
    }
}

//FX07 vx := delay
pub fn set_vx_as_delay(variable_registers: &mut [u8; 16], x: usize, delay: u8) {
    variable_registers[x] = delay;
}

// FX0A vx := key Wait for a keypress
pub fn waiting_for_key(
    x: usize,
    keypad: [bool; 16],
    variable_registers: &mut [u8; 16],
    program_counter: &mut u16,
) {
    let mut pressed_key: Option<u8> = None;
    for i in 0..keypad.len() {
        if keypad[i] {
            pressed_key = Some(i as u8);
        }
    }
    match pressed_key {
        Some(key) => {
            variable_registers[x] = key;
        }
        None => {
            *program_counter -= PC_STEP;
        }
    }
}

// FX15 delay := vx
pub fn set_delay_as_vx(variable_registers: [u8; 16], x: usize, delay: &mut u8) {
    *delay = variable_registers[x];
}

// FX18 buzzer := vx
pub fn set_buzzer_as_vx(variable_registers: [u8; 16], x: usize, buzzer: &mut u8) {
    *buzzer = variable_registers[x];
}

// FX1E - add to index register
pub fn add_vx_to_index_register(index_register: &mut u16, variable_registers: [u8; 16], x: usize) {
    *index_register += variable_registers[x] as u16;
}

// FX55 - Save v0-vx to i through (i+x)
pub fn store(
    memory: &mut [u8; MEMORY_SIZE],
    index_register: u16,
    variable_registers: [u8; 16],
    x: usize,
) {
    for v_index in 0..x + 1 {
        memory[(index_register as usize) + v_index] = variable_registers[v_index];
    }
}
// FX65 - load v0-vx to i through (i+x)
pub fn load(
    memory: [u8; MEMORY_SIZE],
    index_register: u16,
    variable_registers: &mut [u8; 16],
    x: usize,
) {
    for v_index in 0..x + 1 {
        variable_registers[v_index] = memory[(index_register as usize) + v_index];
    }
}

// FX29 - set index register to the address of font character
pub fn set_font_character(index_register: &mut u16, variable_registers: [u8; 16], x: usize) {
    let character = variable_registers[x];
    let font_step = 5; // how much bytes each font char occupies
    *index_register = (font_step * character) as u16;
}

// FX33 - store digits in memory
pub fn store_digits_in_memory(
    memory: &mut [u8; MEMORY_SIZE],
    index_register: u16,
    variable_registers: [u8; 16],
    x: usize,
) {
    let num = variable_registers[x];
    let digit1 = num / 100;
    let digit2: u8 = (num - (digit1 * 100)) / 10;
    let digit3: u8 = num - ((digit1 * 100) + (digit2 * 10));
    memory[index_register as usize] = digit1;
    memory[(index_register + 1) as usize] = digit2;
    memory[(index_register + 2) as usize] = digit3;
}
