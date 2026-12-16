use financas_rust::financas::{
    adicionar_transacao, aportar_meta, carregar, criar_meta, exportar_csv_para_arquivo, formatar,
    importar_csv_de_arquivo, listar_transacoes, mes_valido, parse_valor, percentual_meta,
    remover_transacao, resumir, salvar, Estado, FiltroTransacoes,
};
use std::env;
use std::process;

fn caminho_dados() -> String {
    match env::var("DADOS_CAMINHO") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => "dados.json".to_string(),
    }
}

fn ajuda() {
    println!("financas-rust - CLI de financas pessoais (valores em centavos no JSON)");
    println!();
    println!("Uso:");
    println!("  financas adicionar <entrada|saida> <valor> <categoria> <AAAA-MM-DD> <descricao...>");
    println!("  financas listar [--tipo entrada|saida] [--categoria NOME] [--mes AAAA-MM]");
    println!("  financas resumo <AAAA-MM>");
    println!("  financas remover <id>");
    println!("  financas exportar <arquivo.csv>");
    println!("  financas importar <arquivo.csv>");
    println!("  financas meta criar <nome> <valor_objetivo> [prazo AAAA-MM]");
    println!("  financas meta aportar <id> <valor>");
    println!("  financas meta listar");
    println!("  financas ajuda");
    println!();
    println!("Valor: 49,90 | 12.34 | 1.234,56 | 100   Env: DADOS_CAMINHO (padrao dados.json)");
}

fn sair_com_erro(msg: &str) -> ! {
    eprintln!("Erro: {}", msg);
    process::exit(1);
}

fn salvar_ou_sair(estado: &Estado, caminho: &str) {
    if let Err(e) = salvar(estado, caminho) {
        sair_com_erro(&e);
    }
}

fn valor_ou_sair(texto: &str) -> i64 {
    match parse_valor(texto) {
        Some(v) => v,
        None => sair_com_erro(&format!(
            "valor invalido: '{}' (use 49,90, 12.34 ou 1.234,56)",
            texto
        )),
    }
}

fn id_ou_sair(texto: &str) -> u64 {
    match texto.parse::<u64>() {
        Ok(v) => v,
        Err(_) => sair_com_erro(&format!("id invalido: '{}'", texto)),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        ajuda();
        process::exit(1);
    }
    let comando = args[1].as_str();
    if comando == "ajuda" || comando == "--help" || comando == "-h" {
        ajuda();
        return;
    }

    let caminho = caminho_dados();
    let mut estado = carregar(&caminho);

    match comando {
        "adicionar" => {
            if args.len() < 7 {
                sair_com_erro(
                    "uso: adicionar <entrada|saida> <valor> <categoria> <AAAA-MM-DD> <descricao...>",
                );
            }
            let valor = valor_ou_sair(&args[3]);
            let descricao = args[6..].join(" ");
            match adicionar_transacao(&mut estado, &descricao, &args[2], valor, &args[4], &args[5]) {
                Ok(t) => {
                    salvar_ou_sair(&estado, &caminho);
                    println!(
                        "Transacao #{} adicionada: {} {} ({}, {}, {})",
                        t.id, t.tipo, formatar(t.valor_centavos), t.categoria, t.data, t.descricao
                    );
                }
                Err(e) => sair_com_erro(&e),
            }
        }
        "listar" => {
            let mut filtro = FiltroTransacoes::default();
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--tipo" => {
                        i += 1;
                        if i >= args.len() {
                            sair_com_erro("--tipo requer valor");
                        }
                        filtro.tipo = Some(args[i].clone());
                    }
                    "--categoria" => {
                        i += 1;
                        if i >= args.len() {
                            sair_com_erro("--categoria requer valor");
                        }
                        filtro.categoria = Some(args[i].clone());
                    }
                    "--mes" => {
                        i += 1;
                        if i >= args.len() {
                            sair_com_erro("--mes requer valor");
                        }
                        filtro.mes = Some(args[i].clone());
                    }
                    outro => sair_com_erro(&format!("argumento desconhecido: {}", outro)),
                }
                i += 1;
            }
            let lista = listar_transacoes(&estado, &filtro);
            if lista.is_empty() {
                println!("Nenhuma transacao encontrada.");
            } else {
                for t in &lista {
                    println!(
                        "#{} {} {} {} {} {}",
                        t.id,
                        t.data,
                        t.tipo,
                        formatar(t.valor_centavos),
                        t.categoria,
                        t.descricao
                    );
                }
            }
        }
        "resumo" => {
            if args.len() < 3 {
                sair_com_erro("uso: resumo <AAAA-MM>");
            }
            let mes = args[2].as_str();
            if !mes_valido(mes) {
                sair_com_erro("mes deve estar no formato AAAA-MM");
            }
            let r = resumir(&estado, mes);
            println!("Resumo {}", r.mes);
            println!("Entradas: {}", formatar(r.entradas_centavos));
            println!("Saidas:   {}", formatar(r.saidas_centavos));
            println!("Saldo:    {}", formatar(r.saldo_centavos));
            println!("Transacoes: {}", r.total_transacoes);
            if !r.por_categoria.is_empty() {
                println!("Por categoria (saldo):");
                for (cat, saldo) in &r.por_categoria {
                    println!("  {}: {}", cat, formatar(*saldo));
                }
            }
        }
        "remover" => {
            if args.len() < 3 {
                sair_com_erro("uso: remover <id>");
            }
            let id = id_ou_sair(&args[2]);
            if remover_transacao(&mut estado, id) {
                salvar_ou_sair(&estado, &caminho);
                println!("Transacao #{} removida.", id);
            } else {
                sair_com_erro(&format!("transacao nao encontrada: {}", id));
            }
        }
        "exportar" => {
            if args.len() < 3 {
                sair_com_erro("uso: exportar <arquivo.csv>");
            }
            match exportar_csv_para_arquivo(&estado, &args[2]) {
                Ok(n) => println!("{} transacao(oes) exportada(s) para '{}'.", n, args[2]),
                Err(e) => sair_com_erro(&e),
            }
        }
        "importar" => {
            if args.len() < 3 {
                sair_com_erro("uso: importar <arquivo.csv>");
            }
            // Tudo-ou-nada: importar_csv_de_arquivo so altera o estado em
            // memoria se todas as linhas passarem; em erro, nada e salvo.
            match importar_csv_de_arquivo(&mut estado, &args[2]) {
                Ok(n) => {
                    salvar_ou_sair(&estado, &caminho);
                    println!("{} transacao(oes) importada(s) de '{}'.", n, args[2]);
                }
                Err(e) => sair_com_erro(&e),
            }
        }
        "meta" => {
            if args.len() < 3 {
                sair_com_erro("uso: meta criar|aportar|listar ... (use 'ajuda')");
            }
            match args[2].as_str() {
                "criar" => {
                    if args.len() < 5 {
                        sair_com_erro("uso: meta criar <nome> <valor_objetivo> [prazo]");
                    }
                    let valor = valor_ou_sair(&args[4]);
                    let prazo = args.get(5).map(|s| s.as_str()).unwrap_or("");
                    match criar_meta(&mut estado, &args[3], valor, prazo) {
                        Ok(m) => {
                            salvar_ou_sair(&estado, &caminho);
                            println!(
                                "Meta #{} criada: {} objetivo {}",
                                m.id,
                                m.nome,
                                formatar(m.valor_objetivo_centavos)
                            );
                        }
                        Err(e) => sair_com_erro(&e),
                    }
                }
                "aportar" => {
                    if args.len() < 5 {
                        sair_com_erro("uso: meta aportar <id> <valor>");
                    }
                    let id = id_ou_sair(&args[3]);
                    let valor = valor_ou_sair(&args[4]);
                    match aportar_meta(&mut estado, id, valor) {
                        Ok(m) => {
                            salvar_ou_sair(&estado, &caminho);
                            println!(
                                "Aporte na meta #{}: {} de {} ({:.1}%)",
                                m.id,
                                formatar(valor),
                                formatar(m.valor_atual_centavos),
                                percentual_meta(&estado, m.id).unwrap_or(0.0)
                            );
                        }
                        Err(e) => sair_com_erro(&e),
                    }
                }
                "listar" => {
                    if estado.metas.is_empty() {
                        println!("Nenhuma meta encontrada.");
                    } else {
                        for m in &estado.metas {
                            println!(
                                "#{} {} {}/{} ({:.1}%) prazo={}",
                                m.id,
                                m.nome,
                                formatar(m.valor_atual_centavos),
                                formatar(m.valor_objetivo_centavos),
                                percentual_meta(&estado, m.id).unwrap_or(0.0),
                                if m.prazo.is_empty() { "-" } else { m.prazo.as_str() }
                            );
                        }
                    }
                }
                outro => sair_com_erro(&format!("subcomando de meta desconhecido: {}", outro)),
            }
        }
        outro => {
            eprintln!("Comando desconhecido: {}", outro);
            ajuda();
            process::exit(1);
        }
    }
}
