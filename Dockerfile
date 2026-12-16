FROM rust:1-alpine AS builder
WORKDIR /app
COPY . .
RUN cargo test --release && cargo build --release

FROM alpine:3.20
COPY --from=builder /app/target/release/financas-rust /usr/local/bin/financas
ENV DADOS_CAMINHO=/dados/financas.json
VOLUME ["/dados"]
ENTRYPOINT ["financas"]
CMD ["ajuda"]
