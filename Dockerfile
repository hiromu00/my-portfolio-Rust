# Stage 1: ビルド
FROM rust:bookworm AS builder
WORKDIR /app

# 依存関係のキャッシュ用に先に Cargo ファイルをコピー
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs
RUN cargo build --release && rm -rf src

# ソースコード・テンプレート・静的ファイルをコピーしてビルド
COPY src ./src
COPY templates ./templates
COPY static ./static
RUN touch src/main.rs && cargo build --release

# Stage 2: 本番イメージ
FROM debian:bookworm-slim AS runner
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd --system --gid 1001 appuser \
    && useradd --system --uid 1001 --gid appuser appuser

COPY --from=builder /app/target/release/my-portfolio-rust ./
COPY --from=builder /app/templates ./templates
COPY --from=builder /app/static ./static

USER appuser

ENV PORT=8080
EXPOSE 8080

CMD ["./my-portfolio-rust"]
