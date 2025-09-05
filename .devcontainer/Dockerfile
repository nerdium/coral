ARG RUST_VERSION=1.89.0
FROM rust:${RUST_VERSION}

RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential pkg-config libssl-dev libsqlite3-dev \
        curl ca-certificates git \
        gdb lldb \
 && rm -rf /var/lib/apt/lists/*

ARG USER_UID=1000
ARG USER_GID=1000
RUN groupadd --gid ${USER_GID} vscode \
 && useradd --uid ${USER_UID} --gid ${USER_GID} -m vscode \
 && mkdir -p /home/vscode/.cargo /home/vscode/.rustup \
 && chown -R vscode:vscode /home/vscode

USER vscode
WORKDIR /workspaces

ENV CARGO_HOME=/home/vscode/.cargo
ENV RUSTUP_HOME=/home/vscode/.rustup
ENV PATH="${CARGO_HOME}/bin:${PATH}"

RUN rustup default stable
RUN rustup component add clippy rustfmt
RUN cargo install cargo-edit bacon cargo-nextest --locked || true

SHELL ["/bin/bash", "-lc"]