FROM rust:1.100.0-slim AS build

RUN apt-get update && apt-get install -y \
    build-essential \
    pkg-config \
    libasound2-dev \
    libudev-dev \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY roms ./roms

RUN cargo build --release

RUN find /app/target/release -maxdepth 1 -type f -executable \
    ! -name "*.so" \
    -exec sh -c 'cp "$1" /app/chip8-bin' _ {} \; \
    && test -f /app/chip8-bin


FROM debian:trixie-slim

RUN apt-get update && apt-get install -y \
    libasound2 \
    libxcursor1 \
    libxi6 \
    libx11-6 \
    libxext6 \
    libxrandr2 \
    libxrender1 \
    libudev1 \
    libxkbcommon0 \
    libwayland-client0 \
    libwayland-cursor0 \
    libwayland-egl1 \
    libegl1 \
    libgl1 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=build /app/chip8-bin ./chip8
COPY --from=build /app/roms ./roms

# Same uid as the desktop user (WSLg, and the first user on most Linux systems),
# so the app can open the host's Wayland socket.
USER 1000:1000

ENTRYPOINT ["./chip8"]
