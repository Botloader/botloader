FROM lukemathwalker/cargo-chef:latest-rust-1.96.1-bookworm AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Build only the dependencies, so this layer stays cached until they change
RUN cargo chef cook --release --bin backend --recipe-path recipe.json

COPY . .
# Set by CI from the release git tag, e.g. "2026.5.1"; when empty the build
# falls back to git describe / "dev" (see components/common/build.rs)
ARG BOTLOADER_VERSION=""
ENV BOTLOADER_VERSION=$BOTLOADER_VERSION
RUN cargo build --release --bin backend

#run
FROM debian:bookworm AS runtime
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates

COPY --from=builder /app/target/release/backend /usr/local/bin/backend

ENV BL_BROKER_RPC_LISTEN_ADDR="0.0.0.0:7480"
EXPOSE 7480

ENV BL_BROKER_HTTP_API_LISTEN_ADDR="0.0.0.0:7449"
EXPOSE 7449

ENV BOT_RPC_LISTEN_ADDR="0.0.0.0:7448"
EXPOSE 7448

# scheduler metrics
EXPOSE 7803

# broker metrics
EXPOSE 7802

# webapi metrics
EXPOSE 7801

# webapi listen addr
EXPOSE 7447


ENTRYPOINT ["/usr/local/bin/backend"]
