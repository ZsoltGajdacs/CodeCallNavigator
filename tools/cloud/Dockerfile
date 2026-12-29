FROM node:24-trixie-slim AS compiler
WORKDIR /opt/ts
RUN npm install --ignore-scripts --no-audit --no-fund --save-exact \
    typescript@6.0.3 react@19.3.1 react-dom@19.3.1 next@16.5.3

FROM python:3.13-slim-trixie
COPY --from=compiler /usr/local/bin/node /usr/local/bin/node
COPY --from=compiler /opt/ts/node_modules /opt/ts/node_modules
ENV CODECALLNAVIGATOR_TS_NODE_MODULES=/opt/ts/node_modules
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
COPY Cargo.lock /tmp/reference/
COPY crates/codecallnavigator-core/Cargo.toml /tmp/reference/crates/codecallnavigator-core/
COPY crates/codecallnavigator-engine/Cargo.toml /tmp/reference/crates/codecallnavigator-engine/
RUN cd /tmp/reference && mkdir -p crates/codecallnavigator-core/src crates/codecallnavigator-engine/src && \
    touch crates/codecallnavigator-core/src/lib.rs crates/codecallnavigator-engine/src/ccnavigator.rs && \
    cp Cargo.lock crates/codecallnavigator-engine/ && \
    cargo fetch --manifest-path crates/codecallnavigator-engine/Cargo.toml && rm -rf /tmp/reference

# Populate the verified package cache before running with --network none.
COPY blood/ /tmp/blood-deps/
RUN cd /tmp/blood-deps && cp package.lock expected.lock && blood pkg fetch && cmp expected.lock package.lock && blood pkg fetch --frozen
