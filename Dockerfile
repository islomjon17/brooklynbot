# syntax=docker/dockerfile:1

FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY .cargo ./.cargo

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 --shell /usr/sbin/nologin botuser

WORKDIR /app

COPY --from=builder /app/target/release/telegram-invite-bot /usr/local/bin/telegram-invite-bot

USER botuser

ENV RUST_LOG=info
ENV HEALTH_PORT=8080

EXPOSE 8080

STOPSIGNAL SIGTERM

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD ["/usr/local/bin/telegram-invite-bot", "healthcheck"]

CMD ["/usr/local/bin/telegram-invite-bot"]
