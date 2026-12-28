FROM python:3.13-slim-trixie
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates clang curl git libc6-dev lsof procps \
    && rm -rf /var/lib/apt/lists/*
COPY requirements-verification.txt /tmp/requirements-verification.txt
RUN python -m pip install --no-cache-dir --require-hashes -r /tmp/requirements-verification.txt
COPY tools/setup-blood-environment.sh /tmp/setup-blood-environment.sh
RUN BLOOD_INSTALL_DIR=/opt/blood bash /tmp/setup-blood-environment.sh
ENV PATH="/opt/blood:${PATH}" PYTHON=python3.13
WORKDIR /workspace

# Seed the reference crate without loading the desktop workspace or downloading Rune.
ENV CARGO_HOME=/usr/local/cargo RUSTUP_HOME=/usr/local/rustup PATH="/usr/local/cargo/bin:${PATH}"
COPY --from=rust:1.100.0-slim-trixie /usr/local/cargo /usr/local/cargo
COPY --from=rust:1.100.0-slim-trixie /usr/local/rustup /usr/local/rustup
COPY Cargo.lock crates/codecallnavigator-core/Cargo.toml /tmp/reference/
RUN cd /tmp/reference && mkdir src && touch src/lib.rs && cargo fetch && rm -rf /tmp/reference

# Populate the verified package cache before running with --network none.
COPY blood/ /tmp/blood-deps/
RUN cd /tmp/blood-deps && blood pkg fetch && blood pkg fetch --frozen
