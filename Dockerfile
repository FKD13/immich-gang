FROM rust:alpine3.25 AS build

WORKDIR /app

RUN apk update && apk add upx

COPY db db
COPY queries queries
COPY src src
COPY templates templates
COPY Cargo.* .

RUN cargo build -r && \
    upx --lzma --best target/release/immich-gang

FROM alpine:3.25

COPY --from=build /app/target/release/immich-gang /bin

CMD ["immich-gang"]
