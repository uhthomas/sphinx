FROM rust:1.86.0-slim-bookworm AS build

WORKDIR /build

COPY . .

RUN cargo build --release

FROM gcr.io/distroless/cc-debian12

COPY --from=build /build/target/release/sphinx /usr/local/bin/sphinx

CMD ["/usr/local/bin/sphinx"]
