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
