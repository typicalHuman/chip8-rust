// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

use crate::constants::PC_STEP;
use crate::emulator::Emulator;

use crate::opcodes::{
    add_immediate, add_vx_to_index_register, add_xy, bitwise_and_xy, bitwise_or_xy, bitwise_xor_xy,
    call_subroutine, clear_screen, draw, exit_subroutine, jump, jump0, left_shift_xy, load,
    make_equal_xy, random, right_shift_xy, set_buzzer_as_vx, set_delay_as_vx, set_font_character,
    set_index_register, set_register, set_vx_as_delay, skip_if_equal, skip_if_equal_xy,
    skip_if_key_not_pressed, skip_if_key_pressed, skip_if_not_equal, skip_if_not_equal_xy, store,
    store_digits_in_memory, sub_xy, sub_yx, waiting_for_key,
};

pub fn run_rom(emulator: &mut Emulator, steps_counter: u32) {
    let memory = emulator.memory.clone();
    let mut counter = steps_counter;
    while counter > 0 && emulator.program_counter < memory.len() as u16 {
        let current_pc: usize = emulator.program_counter as usize;
        let high: u8 = emulator.memory[current_pc];
        let low: u8 = emulator.memory[current_pc + 1];
        let opcode: u16 = ((high as u16) << 8) | (low as u16);
        let x = ((opcode >> 8) & 0xF) as usize;
        let y = ((opcode >> 4) & 0xF) as usize;
        let n = (opcode & 0xF) as u8;
        let nn = (opcode & 0xFF) as u8;
        let nnn = opcode & 0x0FFF;
        //println!("{:X}", opcode);
        match opcode & 0xF000 {
            0x0000 => match opcode & 0x000F {
                0x0000 => {
                    clear_screen(&mut emulator.display);
                }
                0x000E => {
                    exit_subroutine(&mut emulator.program_counter, &mut emulator.stack);
                }
                _ => {}
            },
            0x1000 => {
                jump(&mut emulator.program_counter, nnn - PC_STEP); // - PC_STEP to account for skip in this cycle
            }
            0x2000 => {
                call_subroutine(&mut emulator.program_counter, &mut emulator.stack, nnn);
            }
            0x3000 => {
                skip_if_equal(
                    &mut emulator.program_counter,
                    &mut emulator.variable_registers,
                    x,
                    nn,
                );
            }
            0x4000 => {
                skip_if_not_equal(
                    &mut emulator.program_counter,
                    &mut emulator.variable_registers,
                    x,
                    nn,
                );
            }
            0x5000 => {
                skip_if_equal_xy(
                    &mut emulator.program_counter,
                    &mut emulator.variable_registers,
                    x,
                    y,
                );
            }
            0x6000 => {
                // 6XNN - Set register
                set_register(&mut emulator.variable_registers, x, nn);
            }
            0x7000 => {
                // 7XNN - Add immediate
                add_immediate(&mut emulator.variable_registers, x, nn);
            }
            0x8000 => match opcode & 0x000F {
                0x0000 => {
                    make_equal_xy(&mut emulator.variable_registers, x, y);
                }
                0x0001 => {
                    bitwise_or_xy(&mut emulator.variable_registers, x, y);
                }
                0x0002 => {
                    bitwise_and_xy(&mut emulator.variable_registers, x, y);
                }
                0x0003 => {
                    bitwise_xor_xy(&mut emulator.variable_registers, x, y);
                }
                0x0004 => {
                    add_xy(&mut emulator.variable_registers, x, y);
                }
                0x0005 => {
                    sub_xy(&mut emulator.variable_registers, x, y);
                }
                0x0006 => {
                    right_shift_xy(&mut emulator.variable_registers, x, y);
                }
                0x0007 => {
                    sub_yx(&mut emulator.variable_registers, x, y);
                }
                0x000E => {
                    left_shift_xy(&mut emulator.variable_registers, x, y);
                }
                _ => {}
            },
            0x9000 => {
                skip_if_not_equal_xy(
                    &mut emulator.program_counter,
                    &mut emulator.variable_registers,
                    x,
                    y,
                );
            }
            0xA000 => {
                set_index_register(&mut emulator.index_register, nnn);
            }
            0xB000 => {
                jump0(
                    &mut emulator.program_counter,
                    emulator.variable_registers,
                    nnn,
                );
            }
            0xC000 => {
                random(&mut emulator.variable_registers, x, nn);
            }
            0xD000 => {
                draw(
                    emulator.memory.clone(),
                    &mut emulator.display,
                    &mut emulator.variable_registers,
                    emulator.index_register,
                    x,
                    y,
                    n,
                );
            }
            0xE000 => match opcode & 0x000F {
                0x000E => {
                    skip_if_key_pressed(
                        emulator.variable_registers,
                        emulator.keypad,
                        &mut emulator.program_counter,
                        x,
                    );
                }
                0x0001 => {
                    skip_if_key_not_pressed(
                        emulator.variable_registers,
                        emulator.keypad,
                        &mut emulator.program_counter,
                        x,
                    );
                }
                _ => {}
            },
            0xF000 => match opcode & 0x000F {
                0x0003 => {
                    store_digits_in_memory(
                        &mut emulator.memory,
                        emulator.index_register,
                        emulator.variable_registers,
                        x,
                    );
                }
                0x0007 => {
                    set_vx_as_delay(&mut emulator.variable_registers, x, emulator.delay_timer)
                }
                0x000A => {
                    waiting_for_key(
                        x,
                        emulator.keypad,
                        &mut emulator.variable_registers,
                        &mut emulator.program_counter,
                    );
                }

                0x0008 => {
                    set_buzzer_as_vx(emulator.variable_registers, x, &mut emulator.sound_timer);
                }
                0x000E => {
                    add_vx_to_index_register(
                        &mut emulator.index_register,
                        emulator.variable_registers,
                        x,
                    );
                }
                0x0005 => match opcode & 0x00F0 {
                    0x0010 => {
                        set_delay_as_vx(emulator.variable_registers, x, &mut emulator.delay_timer);
                    }
                    0x0050 => {
                        store(
                            &mut emulator.memory,
                            emulator.index_register,
                            emulator.variable_registers,
                            x,
                        );
                    }
                    0x0060 => {
                        load(
                            emulator.memory,
                            emulator.index_register,
                            &mut emulator.variable_registers,
                            x,
                        );
                    }
                    _ => {}
                },
                0x0009 => {
                    set_font_character(
                        &mut emulator.index_register,
                        emulator.variable_registers,
                        x,
                    );
                }
                _ => {}
            },
            _ => {}
        }
        counter -= 1;
        emulator.program_counter += PC_STEP;
    }
}
