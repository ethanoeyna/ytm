FROM rust:1.100.1-slim-trixie

RUN apt-get update \
 && apt-get install -y --no-install-recommends clang lld llvm nsis pkg-config libssl-dev \
 && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-pc-windows-msvc \
 && rustup component add clippy rustfmt \
 && cargo install --locked cargo-xwin@0.25.0 tauri-cli@2.13.1 \
 && rm -rf /usr/local/cargo/registry /usr/local/cargo/git

# tauri-cli asks pkg-config for the Linux tray library even when bundling for Windows; a stub answers it without GTK.
RUN printf 'libdir=/usr/lib\nName: ayatana-appindicator3-0.1\nDescription: stub for tauri-cli\nVersion: 0.0\nLibs: -L/usr/lib\n' \
    > /usr/share/pkgconfig/ayatana-appindicator3-0.1.pc
