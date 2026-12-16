# rust-cli-m1000 — CLI de finanças (Rust)

CLI em Rust (apenas `serde`/`serde_json`) para finanças pessoais.
Valores monetários em **centavos inteiros** no JSON; na linha de comando você digita
`49,90`, `12.34` ou `1.234,56` e a CLI converte/formatar (`R$ 1.234,56`).

Persistência em arquivo JSON no caminho de `DADOS_CAMINHO` (padrão `dados.json`).

## Novidades

### Importar/exportar CSV

Novos comandos `exportar <arquivo.csv>` e `importar <arquivo.csv>`, com parser
CSV próprio (sem crates novas). O arquivo é intercambiável: **não contém IDs
internos** — na importação, os IDs continuam a sequência existente
(`max + 1`, como em `adicionar`).

Formato estável — uma transação por linha, nesta ordem de colunas:

```csv
data,descricao,tipo,categoria,valorCentavos
2026-01-06,Mercado,saida,comida,4990
2026-01-07,"Padaria, bairro ""centro""",saida,comida,1250
```

Regras:

- `valorCentavos` é **inteiro em centavos** (`4990` = R$ 49,90), para
  round-trip exato — nunca `49,90` neste formato. Corresponde ao campo
  `valor_centavos` do JSON; na importação, o cabeçalho com esse nome
  (`valor_centavos`) também é aceito, mas a exportação usa sempre
  `valorCentavos`.
- A exportação sempre inclui o cabeçalho e segue a **ordem atual das
  transações** (ordem de inserção/cadastro, a mesma de `listar` sem filtro).
  Estado vazio exporta só o cabeçalho.
- Campos com vírgula, aspas ou quebra de linha vão entre aspas duplas, com
  as aspas internas dobradas (`""`). O parser aceita aspas com vírgulas,
  aspas dobradas e quebras de linha dentro de aspas, finais `\n`/`\r\n` e
  BOM inicial; linhas em branco são ignoradas.
- O cabeçalho é **opcional na importação** (detectado pela primeira linha
  não vazia); com ou sem ele, o resultado é o mesmo.
- Cada linha reutiliza as validações de `adicionar`: data `AAAA-MM-DD`
  válida, `tipo` `entrada`/`saida`, descrição não vazia e valor > 0.
  `categoria` vazia vira `geral`.
- **Tudo-ou-nada**: se qualquer linha falhar, a CLI imprime
  `Erro: linha N: ...` no stderr, sai com código `1` e **nada é persistido**
  (o JSON de dados não é gravado). Ao final, a importação/exportação
  informa quantas transações foram importadas/exportadas. As metas não são
  afetadas.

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
docker run --rm -v dados-rust:/dados rust-cli-m1000 exportar /dados/transacoes.csv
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
cargo run -- exportar transacoes.csv
cargo run -- importar transacoes.csv
```

## Comandos

| Comando | Descrição |
|---|---|
| `adicionar <entrada\|saida> <valor> <categoria> <AAAA-MM-DD> <descricao...>` | nova transação |
| `listar [--tipo][--categoria][--mes]` | lista filtrada |
| `resumo <AAAA-MM>` | entradas, saídas, saldo e saldo por categoria |
| `remover <id>` | remove transação |
| `exportar <arquivo.csv>` | exporta transações para CSV (ver "Novidades") |
| `importar <arquivo.csv>` | importa transações de CSV, tudo-ou-nada (ver "Novidades") |
| `meta criar <nome> <valor_objetivo> [prazo]` | nova meta (prazo `AAAA-MM`) |
| `meta aportar <id> <valor>` | aporte na meta |
| `meta listar` | metas com percentual |
| `ajuda` | ajuda |

Exit codes: `0` sucesso, `1` erro (mensagem em pt-BR no stderr).
