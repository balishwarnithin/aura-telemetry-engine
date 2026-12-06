FROM rust:latest

WORKDIR /usr/src/app
COPY . .
# Tell Cargo to ONLY compile the main server binary!
RUN cargo build --release --bin aura_blackbox
EXPOSE 9001
ENV PORT=9001
CMD ["cargo", "run", "--release", "--bin", "aura_blackbox"]
