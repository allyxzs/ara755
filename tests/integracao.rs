//! Testes de integração do ARA 755: parser JSON, máscara de segredos,
//! replay/diff, estatísticas, gráfico, rotas do servidor e CLI.

use std::process::Command;

use ara755::exemplo::{fita_atual_demo, fita_demo, replay_demo};
use ara755::grafico::grafico_svg;
use ara755::json::{analisar, campo_string, relatorio_json, valor_json, Valor};
use ara755::nucleo::{
    analisar_fita, impressao_digital, mascarar_fita, mascarar_texto, percentil, por_metodo,
    por_status, relatorio_texto, reproduzir,
};
use ara755::web::{pagina, rotear};

#[test]
fn demo_ancoras() {
    let r = replay_demo();
    assert_eq!(r.total_gravadas, 6);
    assert_eq!(r.iguais, 2);
    assert_eq!(r.divergentes, 3);
    assert_eq!(r.ausentes, 1);
    assert_eq!(r.novas, 1);
    // segredos: gravada (auth POST, senha, cookie, auth DELETE = 4) +
    // atual (auth POST, senha, cookie = 3)
    assert_eq!(r.segredos_mascarados, 7);
    let tipos: Vec<&str> = r.divergencias.iter().map(|d| d.tipo).collect();
    assert_eq!(tipos, vec!["corpo", "status", "cabecalho", "ausente", "status", "corpo", "nova"]);
}

#[test]
fn demo_relatorio_texto() {
    let t = relatorio_texto(&replay_demo());
    assert!(t.contains("2 iguais · 3 divergentes · 1 ausentes · 1 novas"));
    assert!(t.contains("DELETE /carrinho/9"));
    assert!(t.contains("GET /promocoes"));
    assert!(t.contains("status 500 → 200"));
}

#[test]
fn parser_json_completo() {
    let v = analisar(r#"{"a":[1,2.5,true,null,"x\nç"],"b":{"c":-3e2}}"#).unwrap();
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(v.get("b").unwrap().get("c").unwrap().numero(), Some(-300.0));
    assert_eq!(valor_json(&v), r#"{"a":[1,2.5,true,null,"x\nç"],"b":{"c":-300}}"#);
    assert!(analisar("{quebrado").is_err());
    assert!(analisar("{} lixo").is_err());
    assert_eq!(
        campo_string(r#"{"gravada":"oi"}"#, "gravada").as_deref(),
        Some("oi")
    );
    // campo objeto é serializado (UI pode mandar JSON embutido)
    assert_eq!(
        campo_string(r#"{"fita":{"nome":"x"}}"#, "fita").as_deref(),
        Some(r#"{"nome":"x"}"#)
    );
    assert!(matches!(analisar("[]").unwrap(), Valor::Lista(_)));
}

#[test]
fn mascara_cabecalhos_e_corpos() {
    let (fita, quantos) = mascarar_fita(&fita_demo());
    assert_eq!(quantos, 4);
    let post = &fita.interacoes[2];
    assert!(post.cab_req.iter().any(|(k, v)| k == "Authorization" && v == "***"));
    assert!(post.corpo_req.contains("\"senha\":\"***\""));
    assert!(!post.corpo_req.contains("ficticia-nao-use"));
    let (texto, n) = mascarar_texto(r#"{"token": "abc", "nome": "ok", "cvv":"123"}"#);
    assert_eq!(n, 2);
    assert_eq!(texto, r#"{"token": "***", "nome": "ok", "cvv":"***"}"#);
}

#[test]
fn rotacao_de_token_nao_diverge() {
    // mesma fita, só o token mudou: replay limpo
    let gravada = fita_demo();
    let mut atual = fita_demo();
    atual.interacoes[2].cab_req[1].1 = "Bearer outro-token".to_string();
    let r = reproduzir(&gravada, &atual);
    assert!(r.divergencias.is_empty(), "{:?}", r.divergencias);
    assert_eq!(r.iguais, 6);
}

#[test]
fn replay_identico_e_vazio() {
    let f = fita_demo();
    let r = reproduzir(&f, &f);
    assert_eq!((r.iguais, r.divergentes, r.ausentes, r.novas), (6, 0, 0, 0));
    let vazia = analisar_fita(r#"{"nome":"vazia","interacoes":[]}"#).unwrap();
    let r2 = reproduzir(&vazia, &vazia);
    assert_eq!(r2.total_gravadas, 0);
    assert!(relatorio_texto(&r2).contains("Nenhuma divergência"));
    assert!(analisar_fita("{}").is_err());
    assert!(analisar_fita(r#"{"interacoes":[{"caminho":"/x"}]}"#).is_err());
}

#[test]
fn estatisticas_e_impressao() {
    let f = fita_demo();
    assert_eq!(por_metodo(&f)["GET"], 4);
    assert_eq!(por_status(&f)[&500], 1);
    assert_eq!(percentil(&[10.0, 20.0, 30.0, 40.0], 95.0), 40.0);
    assert_eq!(percentil(&[], 95.0), 0.0);
    let a = impressao_digital(&f);
    assert_eq!(a.len(), 16);
    assert_eq!(a, impressao_digital(&fita_demo()));
    assert_ne!(a, impressao_digital(&fita_atual_demo()));
    // trocar só o segredo não muda a impressão (mascarada antes)
    let mut outra = fita_demo();
    outra.interacoes[2].cab_req[1].1 = "Bearer segredo-novo".to_string();
    assert_eq!(a, impressao_digital(&outra));
}

#[test]
fn grafico_deterministico() {
    let g1 = grafico_svg();
    assert_eq!(g1, grafico_svg());
    assert!(g1.contains("ARA 755"));
    assert!(g1.contains("/relatorios/vendas"));
    assert!(g1.contains("7 segredos mascarados"));
}

#[test]
fn json_do_relatorio() {
    let j = relatorio_json(&replay_demo());
    assert!(j.contains("\"iguais\":2"));
    assert!(j.contains("\"tipo\":\"ausente\""));
    assert!(analisar(&j).is_ok());
}

#[test]
fn servidor_rotas() {
    let (status, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"ok\":true"));
    assert!(corpo.contains("\"agente\":\"ara755\""));
    assert!(corpo.contains("\"porta\":7550"));

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(corpo.contains("\"total_gravadas\":6"));

    let pedido = format!(
        "{{\"gravada\":{},\"atual\":{}}}",
        ara755::json::texto_json(ara755::exemplo::FITA_DEMO),
        ara755::json::texto_json(ara755::exemplo::FITA_ATUAL_DEMO)
    );
    let (status, _, corpo) = rotear("POST", "/api/reproduzir", &pedido);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"divergentes\":3"));

    let pedido = format!(
        "{{\"fita\":{}}}",
        ara755::json::texto_json(ara755::exemplo::FITA_DEMO)
    );
    let (status, _, corpo) = rotear("POST", "/api/mascarar", &pedido);
    assert_eq!(status, 200);
    assert!(corpo.contains("\"segredos_mascarados\":4"));
    assert!(!corpo.contains("token-ficticio"));

    assert_eq!(rotear("POST", "/api/reproduzir", "{}").0, 400);
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}

#[test]
fn pagina_e_o_gravador_de_rolo() {
    let p = pagina();
    assert!(p.contains("Gravador de APIs"));
    assert!(p.contains("carretel"));
    assert!(p.contains("PLAY reproduzir"));
    assert!(p.contains("/produtos")); // fita de demo embutida
    assert!(!p.contains("__FITA_DEMO__"));
}

#[test]
fn cli_versao_demo_e_reproduzir() {
    let bin = env!("CARGO_BIN_EXE_ara755");
    let saida = Command::new(bin).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&saida.stdout).contains("ara755 1.0.0"));

    let saida = Command::new(bin).arg("demo").output().unwrap();
    assert!(saida.status.success());
    assert!(String::from_utf8_lossy(&saida.stdout).contains("2 iguais"));

    let raiz = env!("CARGO_MANIFEST_DIR");
    let saida = Command::new(bin)
        .args([
            "reproduzir",
            &format!("{raiz}/exemplo/fita.json"),
            &format!("{raiz}/exemplo/fita-atual.json"),
        ])
        .output()
        .unwrap();
    assert_eq!(saida.status.code(), Some(2)); // divergiu
}
