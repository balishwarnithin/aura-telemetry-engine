FROM rust:latest
WORKDIR /usr/src/app
COPY . .
RUN cargo build --release
EXPOSE 9001
ENV PORT=9001
CMD ["cargo", "run", "--release"]
