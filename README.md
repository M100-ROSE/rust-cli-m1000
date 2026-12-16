# rust-cli-m1000 — CLI de finanças (Rust)

CLI em Rust (apenas `serde`/`serde_json`) para finanças pessoais.
Valores monetários em **centavos inteiros** no JSON; na linha de comando você digita
`49,90`, `12.34` ou `1.234,56` e a CLI converte/formatar (`R$ 1.234,56`).

Persistência em arquivo JSON no caminho de `DADOS_CAMINHO` (padrão `dados.json`).

## Docker

O `Dockerfile` é multi-stage (testa durante o build) e a imagem final é `alpine`
com o binário `financas` em `/usr/local/bin/financas`.

```bash
docker build -t rust-cli-m1000 .
docker run --rm rust-cli-m1000 ajuda

# Um container por comando, compartilhando o volume:
docker run --rm -v dados-rust:/dados rust-cli-m1000 adicionar entrada 1000,00 salario 2026-01-05 Salario
docker run --rm -v dados-rust:/dados rust-cli-m1000 adicionar saida 49,90 comida 2026-01-06 Mercado
docker run --rm -v dados-rust:/dados rust-cli-m1000 listar
docker run --rm -v dados-rust:/dados rust-cli-m1000 resumo 2026-01
docker run --rm -v dados-rust:/dados rust-cli-m1000 meta criar Reserva 500,00 2026-12
docker run --rm -v dados-rust:/dados rust-cli-m1000 meta aportar 1 100,00
docker run --rm -v dados-rust:/dados rust-cli-m1000 meta listar
```

Ou via Compose: serviço `cli`, volume `dados-rust` em `/dados`:

```bash
docker compose run --rm cli adicionar entrada 1000,00 salario 2026-01-05 Salario
docker compose run --rm cli resumo 2026-01
```

## Sem Docker

```bash
cargo test
DADOS_CAMINHO=dados.json cargo run -- adicionar entrada 49,90 comida 2026-01-06 Mercado
cargo run -- listar
cargo run -- resumo 2026-01
```

## Comandos

| Comando | Descrição |
|---|---|
| `adicionar <entrada\|saida> <valor> <categoria> <AAAA-MM-DD> <descricao...>` | nova transação |
| `listar [--tipo][--categoria][--mes]` | lista filtrada |
| `resumo <AAAA-MM>` | entradas, saídas, saldo e saldo por categoria |
| `remover <id>` | remove transação |
| `meta criar <nome> <valor_objetivo> [prazo]` | nova meta (prazo `AAAA-MM`) |
| `meta aportar <id> <valor>` | aporte na meta |
| `meta listar` | metas com percentual |
| `ajuda` | ajuda |

Exit codes: `0` sucesso, `1` erro (mensagem em pt-BR no stderr).
