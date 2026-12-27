# syntax=docker/dockerfile:1
# Orca のワークスペースごとに立てる開発用コンテナ。中で Orca サーバーと pi が動く。
# サイトを Cloud Run で動かすためのイメージではない。
#
# 公開イメージなので、認証情報は入れない。起動時に --env-file で渡す。
# ビルド中に `orca-ide serve` を実行しない。ペアリング用の鍵がイメージに残り、全コンテナで共有される。
#
# ビルドはリポジトリのルートから: docker build -f docker/pi-dev/Dockerfile -t portfolio-rs-dev .

FROM node:24-bookworm-slim AS rust
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN apt-get update \
  && apt-get install -y --no-install-recommends build-essential ca-certificates curl pkg-config \
  && rm -rf /var/lib/apt/lists/*
WORKDIR /toolchain
COPY rust-toolchain.toml .
RUN curl -fsSL https://sh.rustup.rs -o /tmp/rustup-init.sh \
  && sh /tmp/rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain none \
  && rustup toolchain install \
  && chown -R node:node "$CARGO_HOME" "$RUSTUP_HOME"

FROM rust AS cargo-tools
# Cargo.lock の topcoat と同じ版にする
ARG TOPCOAT_CLI_VERSION=0.10.0
RUN cargo install --locked --root /out "topcoat-cli@$TOPCOAT_CLI_VERSION"
ARG JUST_VERSION=1.60.0
RUN cargo install --locked --root /out "just@$JUST_VERSION"

FROM node:24-bookworm-slim AS orca
ARG ORCA_VERSION=1.4.323
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates curl \
  && rm -rf /var/lib/apt/lists/*
WORKDIR /download
RUN arch=$(uname -m | sed 's/x86_64/x64/; s/aarch64/arm64/') \
  && base="https://github.com/stablyai/orca/releases/download/v$ORCA_VERSION" \
  && curl -fsSL --remote-name-all "$base/orca-server-linux-$arch.tar.gz" "$base/orca-server-sha256sums.txt" \
  && sha256sum --check --ignore-missing orca-server-sha256sums.txt \
  && mkdir /opt/orca-server \
  && tar -xzf "orca-server-linux-$arch.tar.gz" -C /opt/orca-server --strip-components=1 --no-same-owner

FROM rust
ARG PI_VERSION=1.12.0
RUN curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg \
    -o /usr/share/keyrings/githubcli-archive-keyring.gpg \
  && chmod 644 /usr/share/keyrings/githubcli-archive-keyring.gpg \
  && echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
    > /etc/apt/sources.list.d/github-cli.list \
  && apt-get update \
  && apt-get install -y --no-install-recommends gh git ripgrep \
  && rm -rf /var/lib/apt/lists/*
RUN npm install -g --ignore-scripts "@earendil-works/pi-coding-agent@$PI_VERSION" \
  && npm cache clean --force
COPY --from=orca /opt/orca-server /opt/orca-server
COPY --from=cargo-tools /out/bin/ /usr/local/bin/
# ログインシェルは /etc/profile で PATH を作り直すので、cargo の場所を足し直す
RUN ln -s /opt/orca-server/bin/orca-ide /usr/local/bin/orca-ide \
  && echo 'export PATH=/usr/local/cargo/bin:$PATH' > /etc/profile.d/cargo.sh

USER node
WORKDIR /home/node
ENTRYPOINT ["orca-ide"]
