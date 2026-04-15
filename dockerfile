FROM rust:latest AS builder

WORKDIR /usr/src/app

COPY backend/Cargo.toml .
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

COPY backend/src ./src

RUN touch src/main.rs
RUN cargo build --release

FROM node:18-slim

WORKDIR /app

RUN apt-get update && apt-get install -y \
    supervisor \
    curl \
    vim \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /usr/src/app/target/release/newsapp /app/backend_server

RUN mkdir -p /app/src/backend
COPY backend/src /app/backend/src
COPY backend/Cargo.toml /app/backend/Cargo.toml

WORKDIR /app/frontend
COPY frontend/package.json frontend/package-lock.json* ./
RUN npm config set registry https://registry.npmmirror.com && \
    npm install

COPY frontend/ .

WORKDIR /app
COPY config/supervisord.conf /etc/supervisor/conf.d/supervisord.conf
COPY docker-entrypoint.sh /docker-entrypoint.sh
RUN chmod +x /docker-entrypoint.sh

RUN useradd -m ctf
RUN chown -R ctf:ctf /app

ENV PATH="/app/frontend:/app/backend:${PATH}"

EXPOSE 80

ENTRYPOINT ["/docker-entrypoint.sh"]