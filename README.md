# CHIP8 Emulator

CHIP8 emulator written in Rust.

![gif](./media/dinorun.gif)

## Controls

1 2 3 4

q w e r

a s d f

z x c v

## Resources

This is what I used to build it:

- Online emulator: https://johnearnest.github.io/Octo/
- CHIP8 specs guide: https://tobiasvl.github.io/blog/write-a-chip-8-emulator/
- CHIP8 codes: https://johnearnest.github.io/Octo/docs/chip8ref.pdf
- Tests/roms - https://github.com/Timendus/chip8-test-suite
- Dinorun rom - https://johnearnest.github.io/chip8Archive/play.html?p=dinorun

## Docker

To run it using docker on windows/linux:

```bash
git clone https://github.com/typicalHuman/chip8-rust
cd chip8-rust
docker compose up --build
```

## License

This project is licensed under [AGPL-3.0-only](LICENSE). The bundled ROMs keep their own licenses (see above).

The author does not consent to the use of this code to train, fine-tune or evaluate machine-learning models.
