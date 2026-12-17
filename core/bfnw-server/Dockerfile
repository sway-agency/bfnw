FROM rust:1-slim AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p bfnw-server

FROM debian:stable-slim
RUN useradd --system --home /data bfnw && mkdir -p /data && chown bfnw /data
COPY --from=build /src/target/release/bfnw-server /usr/local/bin/bfnw-server
USER bfnw
WORKDIR /data
ENV BFNW_BIND=0.0.0.0:8080 BFNW_DB=/data/bfnw.db
EXPOSE 8080
VOLUME /data
CMD ["bfnw-server"]
