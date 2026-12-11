FROM rust:1-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config libwayland-dev libxkbcommon-dev libdbus-1-dev \
    && rm -rf /var/lib/apt/lists/*
# rust-toolchain.toml pins "stable"; install it with the lint/format components
# so the toolchain lives in the image instead of being re-downloaded per run.
RUN rustup toolchain install stable --profile minimal --component clippy,rustfmt
