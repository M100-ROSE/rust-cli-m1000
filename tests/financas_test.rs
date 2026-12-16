use financas_rust::financas::{
    adicionar_transacao, aportar_meta, carregar, criar_meta, formatar, listar_transacoes,
    parse_valor, percentual_meta, remover_transacao, resumir, salvar, Estado, FiltroTransacoes,
};

#[test]
fn parse_aceita_formatos_br_e_us() {
    assert_eq!(parse_valor("49,90"), Some(4990));
    assert_eq!(parse_valor("12.34"), Some(1234));
    assert_eq!(parse_valor("1.234,56"), Some(123456));
    assert_eq!(parse_valor("1.234"), Some(123400));
    assert_eq!(parse_valor("100"), Some(10000));
    assert_eq!(parse_valor("0,05"), Some(5));
    assert_eq!(parse_valor("R$ 10,00"), Some(1000));
    assert_eq!(parse_valor("-10,00"), Some(-1000));
    assert_eq!(parse_valor(""), None);
    assert_eq!(parse_valor("abc"), None);
    assert_eq!(parse_valor("1,2,3"), None);
}

#[test]
fn formatar_agrupa_milhares() {
    assert_eq!(formatar(123456), "R$ 1.234,56");
    assert_eq!(formatar(4990), "R$ 49,90");
    assert_eq!(formatar(0), "R$ 0,00");
    assert_eq!(formatar(5), "R$ 0,05");
    assert_eq!(formatar(100000000), "R$ 1.000.000,00");
    assert_eq!(formatar(-100), "-R$ 1,00");
}

fn estado_exemplo() -> Estado {
    let mut e = Estado::default();
    adicionar_transacao(&mut e, "Salario", "entrada", 100000, "salario", "2026-01-05").unwrap();
    adicionar_transacao(&mut e, "Aluguel", "saida", 25000, "moradia", "2026-01-10").unwrap();
    adicionar_transacao(&mut e, "Onibus", "saida", 5000, "transporte", "2026-01-15").unwrap();
    adicionar_transacao(&mut e, "Extra fev", "entrada", 9999, "salario", "2026-02-01").unwrap();
    e
}

#[test]
fn resumo_mensal() {
    let e = estado_exemplo();
    let r = resumir(&e, "2026-01");
    assert_eq!(r.entradas_centavos, 100000);
    assert_eq!(r.saidas_centavos, 30000);
    assert_eq!(r.saldo_centavos, 70000);
    assert_eq!(r.total_transacoes, 3);
    assert_eq!(r.por_categoria.get("salario"), Some(&100000));
    assert_eq!(r.por_categoria.get("moradia"), Some(&-25000));
}

#[test]
fn listar_filtros_e_remover() {
    let mut e = estado_exemplo();
    let saidas = listar_transacoes(
        &e,
        &FiltroTransacoes {
            tipo: Some("saida".to_string()),
            ..FiltroTransacoes::default()
        },
    );
    assert_eq!(saidas.len(), 2);
    let jan = listar_transacoes(
        &e,
        &FiltroTransacoes {
            mes: Some("2026-01".to_string()),
            ..FiltroTransacoes::default()
        },
    );
    assert_eq!(jan.len(), 3);
    assert!(remover_transacao(&mut e, 1));
    assert!(!remover_transacao(&mut e, 999));
    assert_eq!(e.transacoes.len(), 3);
}

#[test]
fn validacoes() {
    let mut e = Estado::default();
    assert!(adicionar_transacao(&mut e, " ", "entrada", 100, "x", "2026-01-01").is_err());
    assert!(adicionar_transacao(&mut e, "X", "outro", 100, "x", "2026-01-01").is_err());
    assert!(adicionar_transacao(&mut e, "X", "entrada", 0, "x", "2026-01-01").is_err());
    assert!(adicionar_transacao(&mut e, "X", "entrada", 100, "x", "2026-02-30").is_err());
}

#[test]
fn metas_criar_aportar_percentual() {
    let mut e = Estado::default();
    let meta = criar_meta(&mut e, "Viagem", 200000, "2026-12").unwrap();
    assert_eq!(meta.valor_atual_centavos, 0);
    aportar_meta(&mut e, meta.id, 50000).unwrap();
    assert_eq!(percentual_meta(&e, meta.id), Ok(25.0));
    assert!(aportar_meta(&mut e, 999, 100).is_err());
    assert!(percentual_meta(&e, 999).is_err());
    assert!(criar_meta(&mut e, "X", 0, "").is_err());
}

#[test]
fn persistencia_em_temp() {
    let mut caminho = std::env::temp_dir();
    caminho.push(format!("financas-rust-test-{}.json", std::process::id()));
    let caminho_str = caminho.to_string_lossy().to_string();

    let mut e = estado_exemplo();
    let meta = criar_meta(&mut e, "Reserva", 100000, "").unwrap();
    aportar_meta(&mut e, meta.id, 1000).unwrap();
    salvar(&e, &caminho_str).unwrap();

    let carregado = carregar(&caminho_str);
    assert_eq!(carregado.transacoes.len(), 4);
    assert_eq!(carregado.metas.len(), 1);
    assert_eq!(carregado.metas[0].valor_atual_centavos, 1000);

    let _ = std::fs::remove_file(&caminho_str);
    // Arquivo inexistente vira estado vazio, sem panic.
    assert_eq!(carregar(&caminho_str), Estado::default());
}
