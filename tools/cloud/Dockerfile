FROM node:24-trixie-slim AS compiler
WORKDIR /opt/ts
RUN npm install --ignore-scripts --no-audit --no-fund --save-exact \
    typescript@6.0.3 react@19.3.1 react-dom@19.3.1 next@16.5.3

FROM compiler AS compiler_matrix
RUN npm install --ignore-scripts --no-audit --no-fund --save-exact @types/node@24.19.5 @types/react@19.3.4 && \
    npm install --prefix /opt/ts59 --ignore-scripts --no-audit --no-fund --save-exact typescript@5.9.3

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

# Keep the selected Roslyn toolchain and the upstream Git objects available
# offline. The selector still checks out the pinned commit and applies the
# recorded patch in the disposable workspace before building the adapter.
COPY --from=mcr.microsoft.com/dotnet/sdk:11.0.101 /usr/share/dotnet /usr/share/dotnet
ENV DOTNET_ROOT=/usr/share/dotnet PATH="/usr/share/dotnet:${PATH}" DOTNET_CLI_TELEMETRY_OPTOUT=1
RUN apt-get update && apt-get install -y --no-install-recommends libicu76 && rm -rf /var/lib/apt/lists/*
COPY tools/bootstrap.py /opt/ccn/tools/
COPY analyzers.lock.json /opt/ccn/
COPY patches/callatlas-assembly-identity.patch /opt/ccn/patches/
RUN cd /opt/ccn && python tools/bootstrap.py --adapters-only --language csharp && \
    git clone --bare vendor/callatlas /opt/callatlas.git && \
    git config --global url.file:///opt/callatlas.git.insteadOf "$(git -C vendor/callatlas remote get-url origin)" && \
    rm -rf /opt/ccn/vendor

# Prime the two build tools with the same wrapper, dependency locks and
# settings used in the verification checkout. Leave project outputs behind.
COPY --from=maven:3.9-eclipse-temurin-25 /opt/java/openjdk /opt/java/openjdk
COPY --from=maven:3.9-eclipse-temurin-25 /usr/share/maven /usr/share/maven
ENV JAVA_HOME=/opt/java/openjdk PATH="/opt/java/openjdk/bin:/usr/share/maven/bin:${PATH}"
COPY fixtures/gradle/ /opt/ccn/fixtures/gradle/
COPY tools/java-bytecode/ /opt/ccn/tools/java-bytecode/
COPY tools/maven-metadata/ /opt/ccn/tools/maven-metadata/
RUN cd /opt/ccn && python tools/bootstrap.py --adapters-only --language java && \
    git clone --bare vendor/java-callgraph2 /opt/java-callgraph2.git && \
    git config --global url.file:///opt/java-callgraph2.git.insteadOf "$(git -C vendor/java-callgraph2 remote get-url origin)" && \
    rm -rf /opt/ccn/vendor /opt/ccn/tools/java-bytecode /opt/ccn/tools/maven-metadata
COPY tools/verification/maven-settings.xml /opt/ccn/settings.xml
COPY fixtures/maven/ /opt/ccn/fixtures/maven/
RUN cd /opt/ccn && MAVEN_USER_HOME=/opt/maven-cache mvn -B -s settings.xml -f fixtures/maven/reactor/pom.xml test-compile && \
    rm -rf /opt/ccn/fixtures
ENV CODECALLNAVIGATOR_MAVEN_SEED=/opt/maven-cache/repository

# Resolve the Java parity corpus while network access is still available.
COPY fixtures/java-duplicates/ /opt/ccn/fixtures/java-duplicates/
COPY fixtures/reactive-inventory/ /opt/ccn/fixtures/reactive-inventory/
COPY fixtures/spring-events/ /opt/ccn/fixtures/spring-events/
COPY fixtures/jax-rs/ /opt/ccn/fixtures/jax-rs/
RUN set -e; cd /opt/ccn; for project in java-duplicates reactive-inventory spring-events jax-rs; do \
    MAVEN_USER_HOME=/opt/maven-cache mvn -B -s settings.xml -f "fixtures/$project/pom.xml" test-compile; \
    done; rm -rf /opt/ccn/fixtures

COPY --from=compiler_matrix /opt/ts/node_modules /opt/ts/node_modules
COPY --from=compiler_matrix /opt/ts59/node_modules /opt/ts59/node_modules
ENV CODECALLNAVIGATOR_TS59_NODE_MODULES=/opt/ts59/node_modules

# Compiler bridge and real route projects must also work without a network.
RUN rustup component add rust-src
COPY crates/codecallnavigator-core/Cargo.toml /tmp/reference/crates/codecallnavigator-core/
COPY tools/rust-analyzer/Cargo.toml tools/rust-analyzer/Cargo.lock /tmp/reference/tools/rust-analyzer/
COPY fixtures/rust-routes/Cargo.toml fixtures/rust-routes/Cargo.lock /tmp/reference/fixtures/rust-routes/
RUN set -e; cd /tmp/reference; mkdir -p crates/codecallnavigator-core/src; touch crates/codecallnavigator-core/src/lib.rs; \
    for project in tools/rust-analyzer fixtures/rust-routes; do \
    mkdir -p "$project/src"; touch "$project/src/main.rs"; cargo fetch --locked --manifest-path "$project/Cargo.toml"; \
    done; rm -rf /tmp/reference

# Use the fixture locks to seed MediatR for offline mixed-language analysis.
COPY fixtures/mediatr-dispatch/ /tmp/mediatr-dispatch/
RUN cd /tmp/mediatr-dispatch && dotnet restore MediatRDispatch.sln --locked-mode -p:NuGetAudit=false && \
    cd / && rm -rf /tmp/mediatr-dispatch

# Match the desktop reference's pinned dot executable, including JSON output.
COPY tools/release-sources.lock.json /tmp/release-sources.lock.json
RUN apt-get update && apt-get install -y --no-install-recommends make gcc g++ xz-utils pkg-config bison flex && \
    rm -rf /var/lib/apt/lists/* && cd /tmp && \
    python -c 'import json,subprocess; pin=json.load(open("release-sources.lock.json"))["graphviz"]; subprocess.run(["curl","-fsSL",pin["url"],"-o","graphviz.tar.xz"],check=True); open("graphviz.sha256","w").write(pin["sha256"]+"  graphviz.tar.xz\n")' && \
    sha256sum -c graphviz.sha256 && mkdir graphviz && tar -xf graphviz.tar.xz -C graphviz --strip-components=1 && \
    cd graphviz && ./configure --disable-swig --without-x --without-gtk --without-gts --without-webp --without-pangocairo && \
    make -j4 && make install && ldconfig && dot -c && dot -V && \
    cd / && rm -rf /tmp/graphviz /tmp/graphviz.tar.xz /tmp/graphviz.sha256 /tmp/release-sources.lock.json
