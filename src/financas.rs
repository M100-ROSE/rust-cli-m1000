use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transacao {
    pub id: u64,
    pub descricao: String,
    pub tipo: String, // "entrada" | "saida"
    pub valor_centavos: i64,
    pub categoria: String,
    pub data: String, // AAAA-MM-DD
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Meta {
    pub id: u64,
    pub nome: String,
    pub valor_objetivo_centavos: i64,
    pub valor_atual_centavos: i64,
    pub prazo: String, // "" | AAAA-MM | AAAA-MM-DD
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Estado {
    pub transacoes: Vec<Transacao>,
    pub metas: Vec<Meta>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Resumo {
    pub mes: String,
    pub entradas_centavos: i64,
    pub saidas_centavos: i64,
    pub saldo_centavos: i64,
    pub total_transacoes: usize,
    /// Saldo (entradas - saidas) em centavos por categoria.
    pub por_categoria: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FiltroTransacoes {
    pub tipo: Option<String>,
    pub categoria: Option<String>,
    pub mes: Option<String>,
}

/// Cabeçalho canônico do CSV (exportação/importação).
///
/// Ordem estável das colunas: `data,descricao,tipo,categoria,valorCentavos`.
/// `valorCentavos` é o valor inteiro em centavos (`Transacao::valor_centavos`),
/// o que garante round-trip exato, sem arredondamento nem separador decimal.
/// IDs internos não fazem parte do formato, para o arquivo ser intercambiável.
pub const CSV_CABECALHO: &str = "data,descricao,tipo,categoria,valorCentavos";

/// Categoria usada na importação CSV quando a coluna `categoria` vem vazia.
pub const CATEGORIA_PADRAO_CSV: &str = "geral";

fn dias_no_mes(ano: i64, mes: u32) -> u32 {
    match mes {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

pub fn data_valida(data: &str) -> bool {
    let partes: Vec<&str> = data.split('-').collect();
    if partes.len() != 3 {
        return false;
    }
    if partes[0].len() != 4 || partes[1].len() != 2 || partes[2].len() != 2 {
        return false;
    }
    let ano: i64 = match partes[0].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let mes: u32 = match partes[1].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    let dia: u32 = match partes[2].parse() {
        Ok(v) => v,
        Err(_) => return false,
    };
    if !(1..=12).contains(&mes) {
        return false;
    }
    dia >= 1 && dia <= dias_no_mes(ano, mes)
}

pub fn mes_valido(mes: &str) -> bool {
    let partes: Vec<&str> = mes.split('-').collect();
    if partes.len() != 2 || partes[0].len() != 4 || partes[1].len() != 2 {
        return false;
    }
    if partes[0].parse::<i64>().is_err() {
        return false;
    }
    match partes[1].parse::<u32>() {
        Ok(m) => (1..=12).contains(&m),
        Err(_) => false,
    }
}

/// Converte texto monetario para centavos inteiros.
///
/// Aceita "49,90", "12.34", "1.234,56", "1.234" (milhar) e "100".
/// Sinal "-" opcional e prefixo "R$" opcional.
pub fn parse_valor(texto: &str) -> Option<i64> {
    let mut t = texto.trim();
    if let Some(resto) = t.strip_prefix("R$") {
        t = resto.trim();
    }
    if t.is_empty() {
        return None;
    }
    let negativo = t.starts_with('-');
    if negativo || t.starts_with('+') {
        t = &t[1..];
    }
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let centavos: i64 = if t.contains(',') {
        let partes: Vec<&str> = t.split(',').collect();
        if partes.len() != 2 {
            return None;
        }
        let inteiro = partes[0].replace('.', "");
        let fracao = partes[1];
        if inteiro.is_empty() || fracao.is_empty() || fracao.len() > 2 {
            return None;
        }
        let inteiro_val: i64 = inteiro.parse().ok()?;
        let fracao_val: i64 = format!("{:0<2}", fracao).parse().ok()?;
        inteiro_val.checked_mul(100)?.checked_add(fracao_val)?
    } else if t.contains('.') {
        let partes: Vec<&str> = t.split('.').collect();
        if partes.len() == 2 {
            let inteiro = partes[0];
            let fracao = partes[1];
            if inteiro.is_empty() || fracao.is_empty() {
                return None;
            }
            if fracao.len() == 3 {
                // 1.234 = mil e duzentos e trinta e quatro reais
                let sem_ponto = format!("{}{}", inteiro, fracao);
                sem_ponto.parse::<i64>().ok()?.checked_mul(100)?
            } else if fracao.len() <= 2 {
                let inteiro_val: i64 = inteiro.parse().ok()?;
                let fracao_val: i64 = format!("{:0<2}", fracao).parse().ok()?;
                inteiro_val.checked_mul(100)?.checked_add(fracao_val)?
            } else {
                return None;
            }
        } else {
            if partes.iter().any(|p| p.is_empty()) || partes[1..].iter().any(|p| p.len() != 3) {
                return None;
            }
            partes.concat().parse::<i64>().ok()?.checked_mul(100)?
        }
    } else {
        t.parse::<i64>().ok()?.checked_mul(100)?
    };
    Some(if negativo { -centavos } else { centavos })
}

/// Formata centavos inteiros como "R$ 1.234,56" (negativo: "-R$ 1,00").
pub fn formatar(valor_centavos: i64) -> String {
    let sinal = if valor_centavos < 0 { "-" } else { "" };
    let absoluto = valor_centavos.unsigned_abs();
    let reais = absoluto / 100;
    let centavos = absoluto % 100;
    let digitos = reais.to_string();
    let mut grupos: Vec<&str> = Vec::new();
    let mut fim = digitos.len();
    while fim > 0 {
        let inicio = if fim >= 3 { fim - 3 } else { 0 };
        grupos.push(&digitos[inicio..fim]);
        fim = inicio;
    }
    grupos.reverse();
    format!("{}R$ {},{:02}", sinal, grupos.join("."), centavos)
}

pub fn adicionar_transacao(
    estado: &mut Estado,
    descricao: &str,
    tipo: &str,
    valor_centavos: i64,
    categoria: &str,
    data: &str,
) -> Result<Transacao, String> {
    let descricao = descricao.trim();
    if descricao.is_empty() {
        return Err("descricao é obrigatória".to_string());
    }
    let tipo = tipo.trim();
    if tipo != "entrada" && tipo != "saida" {
        return Err("tipo deve ser \"entrada\" ou \"saida\"".to_string());
    }
    if valor_centavos <= 0 {
        return Err("valor deve ser maior que zero".to_string());
    }
    let categoria = categoria.trim();
    if categoria.is_empty() {
        return Err("categoria é obrigatória".to_string());
    }
    let data = data.trim();
    if !data_valida(data) {
        return Err("data deve estar no formato AAAA-MM-DD válida".to_string());
    }
    let id = estado.transacoes.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let tr = Transacao {
        id,
        descricao: descricao.to_string(),
        tipo: tipo.to_string(),
        valor_centavos,
        categoria: categoria.to_string(),
        data: data.to_string(),
    };
    estado.transacoes.push(tr.clone());
    Ok(tr)
}

pub fn listar_transacoes(estado: &Estado, filtro: &FiltroTransacoes) -> Vec<Transacao> {
    estado
        .transacoes
        .iter()
        .filter(|t| {
            if let Some(tipo) = &filtro.tipo {
                if !tipo.is_empty() && &t.tipo != tipo {
                    return false;
                }
            }
            if let Some(cat) = &filtro.categoria {
                if !cat.is_empty() && t.categoria.to_lowercase() != cat.trim().to_lowercase() {
                    return false;
                }
            }
            if let Some(mes) = &filtro.mes {
                if !mes.is_empty() && !t.data.starts_with(mes.trim()) {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect()
}

pub fn resumir(estado: &Estado, mes: &str) -> Resumo {
    let mut r = Resumo {
        mes: mes.to_string(),
        ..Resumo::default()
    };
    for t in &estado.transacoes {
        if !t.data.starts_with(mes) {
            continue;
        }
        r.total_transacoes += 1;
        let saldo_cat = r.por_categoria.entry(t.categoria.clone()).or_insert(0);
        if t.tipo == "entrada" {
            r.entradas_centavos += t.valor_centavos;
            *saldo_cat += t.valor_centavos;
        } else if t.tipo == "saida" {
            r.saidas_centavos += t.valor_centavos;
            *saldo_cat -= t.valor_centavos;
        }
    }
    r.saldo_centavos = r.entradas_centavos - r.saidas_centavos;
    r
}

pub fn remover_transacao(estado: &mut Estado, id: u64) -> bool {
    let antes = estado.transacoes.len();
    estado.transacoes.retain(|t| t.id != id);
    estado.transacoes.len() < antes
}

pub fn criar_meta(
    estado: &mut Estado,
    nome: &str,
    valor_objetivo_centavos: i64,
    prazo: &str,
) -> Result<Meta, String> {
    let nome = nome.trim();
    if nome.is_empty() {
        return Err("nome é obrigatório".to_string());
    }
    if valor_objetivo_centavos <= 0 {
        return Err("valor_objetivo deve ser maior que zero".to_string());
    }
    let prazo = prazo.trim();
    if !prazo.is_empty() && !mes_valido(prazo) && !data_valida(prazo) {
        return Err("prazo deve ser AAAA-MM, AAAA-MM-DD ou vazio".to_string());
    }
    let id = estado.metas.iter().map(|m| m.id).max().unwrap_or(0) + 1;
    let meta = Meta {
        id,
        nome: nome.to_string(),
        valor_objetivo_centavos,
        valor_atual_centavos: 0,
        prazo: prazo.to_string(),
    };
    estado.metas.push(meta.clone());
    Ok(meta)
}

pub fn aportar_meta(estado: &mut Estado, id: u64, valor_centavos: i64) -> Result<Meta, String> {
    if valor_centavos <= 0 {
        return Err("valor deve ser maior que zero".to_string());
    }
    for meta in estado.metas.iter_mut() {
        if meta.id == id {
            meta.valor_atual_centavos += valor_centavos;
            return Ok(meta.clone());
        }
    }
    Err(format!("meta não encontrada: {}", id))
}

pub fn percentual_meta(estado: &Estado, id: u64) -> Result<f64, String> {
    for meta in &estado.metas {
        if meta.id == id {
            if meta.valor_objetivo_centavos <= 0 {
                return Ok(0.0);
            }
            return Ok(meta.valor_atual_centavos as f64 / meta.valor_objetivo_centavos as f64 * 100.0);
        }
    }
    Err(format!("meta não encontrada: {}", id))
}

pub fn carregar(caminho: &str) -> Estado {
    match fs::read_to_string(caminho) {
        Ok(conteudo) => serde_json::from_str(&conteudo).unwrap_or_default(),
        Err(_) => Estado::default(),
    }
}

pub fn salvar(estado: &Estado, caminho: &str) -> Result<(), String> {
    if let Some(pai) = Path::new(caminho).parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai)
                .map_err(|e| format!("erro ao criar pasta '{}': {}", pai.display(), e))?;
        }
    }
    let conteudo =
        serde_json::to_string_pretty(estado).map_err(|e| format!("erro ao serializar: {}", e))?;
    fs::write(caminho, conteudo).map_err(|e| format!("erro ao salvar '{}': {}", caminho, e))
}

// ---------------------------------------------------------------------------
// CSV: exportar / importar
//
// Formato estável, sem IDs internos, uma transação por registro:
//   data,descricao,tipo,categoria,valorCentavos
// `valorCentavos` é inteiro em centavos (4990 = R$ 49,90), para round-trip
// exato. A exportação segue a ordem atual de `Estado.transacoes` (ordem de
// inserção/cadastro, a mesma de `listar` sem filtro) e termina cada linha
// com '\n'. Estado vazio exporta apenas o cabeçalho.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct RegistroCsv {
    campos: Vec<String>,
    /// Linha física (1-based) onde o registro começa; um campo entre aspas
    /// pode ocupar várias linhas físicas.
    linha: usize,
}

/// Escapa um campo CSV: envolve em aspas duplas (dobrando aspas internas)
/// somente quando o campo contém vírgula, aspas, '\n' ou '\r'.
fn escapar_campo_csv(campo: &str) -> String {
    if campo.contains(',') || campo.contains('"') || campo.contains('\n') || campo.contains('\r')
    {
        format!("\"{}\"", campo.replace('"', "\"\""))
    } else {
        campo.to_string()
    }
}

/// Serializa o estado para CSV (cabeçalho + uma linha por transação, na
/// ordem atual das transações). Ver `CSV_CABECALHO` para o formato.
pub fn exportar_csv(estado: &Estado) -> String {
    let mut saida = String::new();
    saida.push_str(CSV_CABECALHO);
    saida.push('\n');
    for t in &estado.transacoes {
        let campos = [
            escapar_campo_csv(&t.data),
            escapar_campo_csv(&t.descricao),
            escapar_campo_csv(&t.tipo),
            escapar_campo_csv(&t.categoria),
            t.valor_centavos.to_string(),
        ];
        saida.push_str(&campos.join(","));
        saida.push('\n');
    }
    saida
}

/// Escreve `exportar_csv(estado)` em `caminho` (cria a pasta-pai, como
/// `salvar`). Retorna quantas transações foram escritas.
pub fn exportar_csv_para_arquivo(estado: &Estado, caminho: &str) -> Result<usize, String> {
    if let Some(pai) = Path::new(caminho).parent() {
        if !pai.as_os_str().is_empty() {
            fs::create_dir_all(pai)
                .map_err(|e| format!("erro ao criar pasta '{}': {}", pai.display(), e))?;
        }
    }
    fs::write(caminho, exportar_csv(estado))
        .map_err(|e| format!("erro ao escrever '{}': {}", caminho, e))?;
    Ok(estado.transacoes.len())
}

/// Parser CSV próprio (sem crates novas), suficiente para o formato acima:
/// campos entre aspas com vírgulas, aspas dobradas (`""` vira `"`) e quebras
/// de linha dentro de aspas; aceita finais de linha `\n` ou `\r\n` e um BOM
/// UTF-8 inicial. Não há sintaxe de comentários: linhas em branco são
/// apenas ignoradas pela importação.
fn analisar_csv(conteudo: &str) -> Result<Vec<RegistroCsv>, String> {
    let caracteres: Vec<char> = conteudo.chars().collect();
    let mut registros: Vec<RegistroCsv> = Vec::new();
    let mut registro: Vec<String> = Vec::new();
    let mut campo = String::new();
    let mut dentro_aspas = false;
    // Verdadeiro quando o campo atual já começou (caractere comum ou aspa
    // de abertura): só então uma aspa NÃO abre um campo citado.
    let mut campo_iniciado = false;
    let mut linha_atual: usize = 1;
    let mut linha_inicio: usize = 1;
    let mut i: usize = 0;
    if !caracteres.is_empty() && caracteres[0] == '\u{feff}' {
        i = 1;
    }
    while i < caracteres.len() {
        let c = caracteres[i];
        if dentro_aspas {
            if c == '"' {
                if i + 1 < caracteres.len() && caracteres[i + 1] == '"' {
                    campo.push('"');
                    i += 2;
                } else {
                    dentro_aspas = false;
                    i += 1;
                }
            } else {
                if c == '\n' {
                    linha_atual += 1;
                }
                campo.push(c);
                i += 1;
            }
        } else if c == '"' && !campo_iniciado {
            dentro_aspas = true;
            campo_iniciado = true;
            i += 1;
        } else if c == ',' {
            registro.push(std::mem::take(&mut campo));
            campo_iniciado = false;
            i += 1;
        } else if c == '\r' || c == '\n' {
            registro.push(std::mem::take(&mut campo));
            registros.push(RegistroCsv {
                campos: std::mem::take(&mut registro),
                linha: linha_inicio,
            });
            campo_iniciado = false;
            if c == '\r' && i + 1 < caracteres.len() && caracteres[i + 1] == '\n' {
                i += 1;
            }
            linha_atual += 1;
            linha_inicio = linha_atual;
            i += 1;
        } else {
            campo.push(c);
            campo_iniciado = true;
            i += 1;
        }
    }
    if dentro_aspas {
        return Err(format!(
            "linha {}: aspas nao fechadas no campo CSV",
            linha_inicio
        ));
    }
    if campo_iniciado || !registro.is_empty() || !campo.is_empty() {
        registro.push(campo);
        registros.push(RegistroCsv {
            campos: registro,
            linha: linha_inicio,
        });
    }
    Ok(registros)
}

/// Reconhece a linha de cabeçalho (primeira linha não vazia). O nome canônico
/// da última coluna é `valorCentavos`; `valor_centavos` (nome do campo em
/// `Transacao`) também é aceito na importação, por compatibilidade.
fn eh_cabecalho_csv(campos: &[String]) -> bool {
    if campos.len() != 5 {
        return false;
    }
    let normalizados: Vec<String> = campos
        .iter()
        .map(|c| c.trim().to_lowercase())
        .collect();
    normalizados[0] == "data"
        && normalizados[1] == "descricao"
        && normalizados[2] == "tipo"
        && normalizados[3] == "categoria"
        && (normalizados[4] == "valorcentavos" || normalizados[4] == "valor_centavos")
}

/// Importa transações de um conteúdo CSV, tudo-ou-nada.
///
/// Aceita arquivo com ou sem cabeçalho (detectado pela primeira linha não
/// vazia). Cada linha é validada reutilizando `adicionar_transacao` (data
/// `AAAA-MM-DD` válida, tipo `entrada`/`saida`, descrição não vazia,
/// valor > 0), com duas regras próprias do formato: `valorCentavos` precisa
/// ser um inteiro em centavos (ex.: `4990`, nunca `49,90`) e `categoria`
/// vazia vira `CATEGORIA_PADRAO_CSV` (`"geral"`). Os IDs continuam a
/// sequência existente (`max + 1`, como em `adicionar_transacao`).
///
/// Se qualquer linha falhar, retorna `Err("linha N: ...")`, não altera
/// `estado` (a importação é feita numa cópia temporária) e nada é
/// persistido pelo chamador. Se tudo passar, retorna quantas foram
/// importadas (0 para conteúdo vazio ou só cabeçalho).
pub fn importar_csv(estado: &mut Estado, conteudo: &str) -> Result<usize, String> {
    let registros = analisar_csv(conteudo)?;
    let mut temporario = estado.clone();
    let mut importadas: usize = 0;
    let mut primeiro_registro = true;
    for registro in &registros {
        if registro.campos.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        if primeiro_registro {
            primeiro_registro = false;
            if eh_cabecalho_csv(&registro.campos) {
                continue;
            }
        }
        if registro.campos.len() != 5 {
            return Err(format!(
                "linha {}: esperado 5 colunas (data,descricao,tipo,categoria,valorCentavos), encontrado {}",
                registro.linha,
                registro.campos.len()
            ));
        }
        let data = registro.campos[0].trim();
        let descricao = registro.campos[1].trim();
        let tipo = registro.campos[2].trim();
        let categoria_bruta = registro.campos[3].trim();
        let categoria = if categoria_bruta.is_empty() {
            CATEGORIA_PADRAO_CSV
        } else {
            categoria_bruta
        };
        let valor_texto = registro.campos[4].trim();
        let valor_centavos: i64 = match valor_texto.parse() {
            Ok(v) => v,
            Err(_) => {
                return Err(format!(
                    "linha {}: valorCentavos invalido: '{}' (inteiro em centavos, ex. 4990)",
                    registro.linha, valor_texto
                ))
            }
        };
        adicionar_transacao(&mut temporario, descricao, tipo, valor_centavos, categoria, data)
            .map_err(|e| format!("linha {}: {}", registro.linha, e))?;
        importadas += 1;
    }
    *estado = temporario;
    Ok(importadas)
}

/// Lê `caminho` e importa o conteúdo com `importar_csv` (tudo-ou-nada).
pub fn importar_csv_de_arquivo(estado: &mut Estado, caminho: &str) -> Result<usize, String> {
    let conteudo =
        fs::read_to_string(caminho).map_err(|e| format!("erro ao ler '{}': {}", caminho, e))?;
    importar_csv(estado, &conteudo)
}
