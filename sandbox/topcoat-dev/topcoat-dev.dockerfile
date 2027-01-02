# syntax=docker/dockerfile:1
# pi のイメージ（Debian 13）に重ねるファイルだけを作る。最後の段に置いたものがサンドボックスに入る。

FROM debian:trixie-slim AS build
RUN apt-get update \
  && apt-get install -y --no-install-recommends build-essential ca-certificates curl pkg-config \
  && rm -rf /var/lib/apt/lists/*
# 環境変数がなくても cargo と rustup が見つけられるよう、agent のホームの既定の場所に入れる
ENV CARGO_HOME=/home/agent/.cargo RUSTUP_HOME=/home/agent/.rustup PATH=/home/agent/.cargo/bin:$PATH
ARG RUST_VERSION
RUN curl -fsSL https://sh.rustup.rs -o /tmp/rustup-init.sh \
  && sh /tmp/rustup-init.sh -y --no-modify-path --profile minimal \
    --default-toolchain "$RUST_VERSION" -c clippy -c rustfmt
ARG TOPCOAT_CLI_VERSION
RUN CARGO_HOME=/tmp/cargo cargo install --locked --root /tools "topcoat-cli@$TOPCOAT_CLI_VERSION"
ARG JUST_VERSION
RUN CARGO_HOME=/tmp/cargo cargo install --locked --root /tools "just@$JUST_VERSION"
# SSH のログインシェルは PATH を作り直すので、どのシェルでも通る /usr/local/bin にリンクを置く
RUN mkdir -p /out/home/agent /out/usr/local/bin \
  && cp /tools/bin/* /out/usr/local/bin/ \
  && mv /home/agent/.cargo /home/agent/.rustup /out/home/agent/ \
  && for bin in /out/home/agent/.cargo/bin/*; do \
       ln -s "/home/agent/.cargo/bin/$(basename "$bin")" /out/usr/local/bin/; \
     done \
  && chown -R 1000:1000 /out/home/agent \
  && chown 1000:1000 /out/usr/local

FROM scratch
COPY --from=build /out/ /
