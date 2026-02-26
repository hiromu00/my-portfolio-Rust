# Rust DevContainer 用 Dockerfile
FROM mcr.microsoft.com/devcontainers/rust:1-1-bookworm

RUN apt-get update \
    && export DEBIAN_FRONTEND=noninteractive \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        git \
        openssh-client \
        pkg-config \
        libssl-dev \
    && apt-get clean \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspaces/my-portfolio-Rust

EXPOSE 8080
