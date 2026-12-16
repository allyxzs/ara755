//! Núcleo do gravador: fitas de interações, máscara de segredos, replay
//! com diff e estatísticas. Tudo determinístico e offline.

use std::collections::BTreeMap;

use crate::json::{analisar, fita_json, Valor};

#[derive(Debug, Clone, PartialEq)]
pub struct Interacao {
    pub metodo: String,
    pub caminho: String,
    pub status: u16,
    pub duracao_ms: f64,
    pub cab_req: Vec<(String, String)>,
    pub cab_resp: Vec<(String, String)>,
    pub corpo_req: String,
    pub corpo_resp: String,
}

impl Interacao {
    pub fn chave(&self) -> String {
        format!("{} {}", self.metodo, self.caminho)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fita {
    pub nome: String,
    pub gravado_em: String,
    pub interacoes: Vec<Interacao>,
}

fn cabecalhos_de(v: Option<&Valor>) -> Vec<(String, String)> {
    match v.and_then(|x| x.objeto()) {
        Some(pares) => pares
            .iter()
            .map(|(k, val)| {
                let texto = match val {
                    Valor::Texto(s) => s.clone(),
                    outro => crate::json::valor_json(outro),
                };
                (k.clone(), texto)
            })
            .collect(),
        None => Vec::new(),
    }
}

pub fn analisar_fita(texto: &str) -> Result<Fita, String> {
    let raiz = analisar(texto)?;
    let lista = raiz
        .get("interacoes")
        .and_then(|v| v.lista())
        .ok_or("a fita precisa de um campo \"interacoes\" (lista)")?;
    let mut interacoes = Vec::new();
    for (idx, item) in lista.iter().enumerate() {
        let metodo = item.get("metodo").and_then(|v| v.texto())
            .ok_or(format!("interação {idx}: falta \"metodo\""))?
            .to_uppercase();
        let caminho = item.get("caminho").and_then(|v| v.texto())
            .ok_or(format!("interação {idx}: falta \"caminho\""))?
            .to_string();
        let status = item.get("status").and_then(|v| v.numero()).unwrap_or(200.0) as u16;
        let duracao_ms = item.get("duracao_ms").and_then(|v| v.numero()).unwrap_or(0.0);
        interacoes.push(Interacao {
            metodo,
            caminho,
            status,
            duracao_ms,
            cab_req: cabecalhos_de(item.get("cabecalhos_req")),
            cab_resp: cabecalhos_de(item.get("cabecalhos_resp")),
            corpo_req: item.get("corpo_req").and_then(|v| v.texto()).unwrap_or("").to_string(),
            corpo_resp: item.get("corpo_resp").and_then(|v| v.texto()).unwrap_or("").to_string(),
        });
    }
    Ok(Fita {
        nome: raiz.get("nome").and_then(|v| v.texto()).unwrap_or("fita sem nome").to_string(),
        gravado_em: raiz.get("gravado_em").and_then(|v| v.texto()).unwrap_or("").to_string(),
        interacoes,
    })
}

const CABECALHOS_SENSIVEIS: &[&str] = &[
    "authorization", "cookie", "set-cookie", "x-api-key", "x-auth-token",
    "proxy-authorization", "x-session-id",
];

pub fn cabecalho_sensivel(nome: &str) -> bool {
    CABECALHOS_SENSIVEIS.contains(&nome.to_lowercase().as_str())
}

const CAMPOS_SENSIVEIS: &[&str] = &[
    "senha", "password", "token", "access_token", "refresh_token", "secret",
    "segredo", "api_key", "apikey", "authorization", "cookie", "cartao", "cvv",
];

/// Mascara valores de campos sensíveis num corpo JSON (ou texto parecido):
/// `"token": "abc"` vira `"token": "***"`. Devolve (texto, quantos).
pub fn mascarar_texto(texto: &str) -> (String, usize) {
    let chars: Vec<char> = texto.chars().collect();
    let minusculas: String = texto.to_lowercase();
    let mut saida = String::with_capacity(texto.len());
    let mut mascarados = 0usize;
    let mut i = 0usize;
    while i < chars.len() {
        let mut mascarou_aqui = false;
        if chars[i] == '"' {
            for campo in CAMPOS_SENSIVEIS {
                let padrao = format!("\"{campo}\"");
                // posição em bytes da versão minúscula a partir do char i
                let byte_i: usize = chars[..i].iter().map(|c| c.len_utf8()).sum();
                if minusculas[byte_i..].starts_with(&padrao) {
                    // copia "campo" e procura ':' seguido de valor entre aspas
                    let fim_chave = i + padrao.chars().count();
                    let mut j = fim_chave;
                    while j < chars.len() && chars[j].is_whitespace() { j += 1; }
                    if j < chars.len() && chars[j] == ':' {
                        j += 1;
                        while j < chars.len() && chars[j].is_whitespace() { j += 1; }
                        if j < chars.len() && chars[j] == '"' {
                            // acha o fim do valor (respeitando escapes)
                            let mut k = j + 1;
                            while k < chars.len() {
                                if chars[k] == '\\' { k += 2; continue; }
                                if chars[k] == '"' { break; }
                                k += 1;
                            }
                            if k < chars.len() {
                                for c in &chars[i..=j] { saida.push(*c); }
                                saida.push_str("***\"");
                                i = k + 1;
                                mascarados += 1;
                                mascarou_aqui = true;
                            }
                        }
                    }
                    break;
                }
            }
        }
        if !mascarou_aqui {
            saida.push(chars[i]);
            i += 1;
        }
    }
    (saida, mascarados)
}

/// Devolve a fita com todos os segredos mascarados e quantos foram.
pub fn mascarar_fita(fita: &Fita) -> (Fita, usize) {
    fn mascarar_cabs(cabs: &[(String, String)]) -> (Vec<(String, String)>, usize) {
        let mut quantos = 0usize;
        let saida = cabs
            .iter()
            .map(|(k, v)| {
                if cabecalho_sensivel(k) && v != "***" {
                    quantos += 1;
                    (k.clone(), "***".to_string())
                } else {
                    (k.clone(), v.clone())
                }
            })
            .collect();
        (saida, quantos)
    }
    let mut total = 0usize;
    let interacoes = fita
        .interacoes
        .iter()
        .map(|i| {
            let (cab_req, n0) = mascarar_cabs(&i.cab_req);
            let (cab_resp, n00) = mascarar_cabs(&i.cab_resp);
            let (corpo_req, n1) = mascarar_texto(&i.corpo_req);
            let (corpo_resp, n2) = mascarar_texto(&i.corpo_resp);
            total += n0 + n00 + n1 + n2;
            Interacao {
                metodo: i.metodo.clone(),
                caminho: i.caminho.clone(),
                status: i.status,
                duracao_ms: i.duracao_ms,
                cab_req,
                cab_resp,
                corpo_req,
                corpo_resp,
            }
        })
        .collect();
    (
        Fita { nome: fita.nome.clone(), gravado_em: fita.gravado_em.clone(), interacoes },
        total,
    )
}

/// Impressão digital FNV-1a (64 bits) da fita já mascarada: estável entre
/// execuções e sensível a qualquer mudança de conteúdo.
pub fn impressao_digital(fita: &Fita) -> String {
    let (mascarada, _) = mascarar_fita(fita);
    let canonico = fita_json(&mascarada);
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in canonico.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[derive(Debug, Clone, PartialEq)]
pub struct Divergencia {
    pub chave: String,
    pub tipo: &'static str, // status | corpo | cabecalho | ausente | nova
    pub detalhe: String,
}

#[derive(Debug, Clone)]
pub struct RelatorioReplay {
    pub nome_fita: String,
    pub total_gravadas: usize,
    pub iguais: usize,
    pub divergentes: usize,
    pub ausentes: usize,
    pub novas: usize,
    pub segredos_mascarados: usize,
    pub duracao_media_gravada: f64,
    pub duracao_media_atual: f64,
    pub p95_gravada: f64,
    pub p95_atual: f64,
    pub impressao_gravada: String,
    pub impressao_atual: String,
    pub divergencias: Vec<Divergencia>,
}

const CABECALHOS_VOLATEIS: &[&str] = &["date", "x-request-id", "content-length", "etag"];

fn media(valores: &[f64]) -> f64 {
    if valores.is_empty() { 0.0 } else { valores.iter().sum::<f64>() / valores.len() as f64 }
}

pub fn percentil(valores: &[f64], p: f64) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    let mut ordenados = valores.to_vec();
    ordenados.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let indice = ((p / 100.0) * ordenados.len() as f64).ceil() as usize;
    ordenados[indice.saturating_sub(1).min(ordenados.len() - 1)]
}

fn resumo_corpo(corpo: &str) -> String {
    let limpo: String = corpo.chars().take(72).collect();
    if corpo.chars().count() > 72 {
        format!("{limpo}…")
    } else {
        limpo
    }
}

/// Reproduz a fita gravada contra a atual. Segredos são mascarados dos dois
/// lados antes de comparar — rotação de token não vira divergência.
pub fn reproduzir(gravada: &Fita, atual: &Fita) -> RelatorioReplay {
    let (gravada_m, seg1) = mascarar_fita(gravada);
    let (atual_m, seg2) = mascarar_fita(atual);
    let mut usadas = vec![false; atual_m.interacoes.len()];
    let mut divergencias = Vec::new();
    let (mut iguais, mut divergentes, mut ausentes) = (0usize, 0usize, 0usize);

    for esperada in &gravada_m.interacoes {
        let pos = atual_m
            .interacoes
            .iter()
            .enumerate()
            .find(|(idx, candidata)| !usadas[*idx] && candidata.chave() == esperada.chave())
            .map(|(idx, _)| idx);
        match pos {
            None => {
                ausentes += 1;
                divergencias.push(Divergencia {
                    chave: esperada.chave(),
                    tipo: "ausente",
                    detalhe: format!("gravada com status {}, não apareceu no replay", esperada.status),
                });
            }
            Some(idx) => {
                usadas[idx] = true;
                let obtida = &atual_m.interacoes[idx];
                let antes = divergencias.len();
                if obtida.status != esperada.status {
                    divergencias.push(Divergencia {
                        chave: esperada.chave(),
                        tipo: "status",
                        detalhe: format!("status {} → {}", esperada.status, obtida.status),
                    });
                }
                if obtida.corpo_resp != esperada.corpo_resp {
                    divergencias.push(Divergencia {
                        chave: esperada.chave(),
                        tipo: "corpo",
                        detalhe: format!(
                            "corpo mudou: {} ⇒ {}",
                            resumo_corpo(&esperada.corpo_resp),
                            resumo_corpo(&obtida.corpo_resp)
                        ),
                    });
                }
                let mapa = |cabs: &[(String, String)]| -> BTreeMap<String, String> {
                    cabs.iter()
                        .filter(|(k, _)| !CABECALHOS_VOLATEIS.contains(&k.to_lowercase().as_str()))
                        .map(|(k, v)| (k.to_lowercase(), v.clone()))
                        .collect()
                };
                let (cab_e, cab_o) = (mapa(&esperada.cab_resp), mapa(&obtida.cab_resp));
                for (nome, valor) in &cab_e {
                    match cab_o.get(nome) {
                        None => divergencias.push(Divergencia {
                            chave: esperada.chave(),
                            tipo: "cabecalho",
                            detalhe: format!("cabeçalho {nome} sumiu (era {valor})"),
                        }),
                        Some(outro) if outro != valor => divergencias.push(Divergencia {
                            chave: esperada.chave(),
                            tipo: "cabecalho",
                            detalhe: format!("cabeçalho {nome}: {valor} → {outro}"),
                        }),
                        _ => {}
                    }
                }
                if divergencias.len() == antes {
                    iguais += 1;
                } else {
                    divergentes += 1;
                }
            }
        }
    }
    let mut novas = 0usize;
    for (idx, interacao) in atual_m.interacoes.iter().enumerate() {
        if !usadas[idx] {
            novas += 1;
            divergencias.push(Divergencia {
                chave: interacao.chave(),
                tipo: "nova",
                detalhe: format!("apareceu no replay com status {}, não estava na fita", interacao.status),
            });
        }
    }
    let dur_g: Vec<f64> = gravada_m.interacoes.iter().map(|i| i.duracao_ms).collect();
    let dur_a: Vec<f64> = atual_m.interacoes.iter().map(|i| i.duracao_ms).collect();
    RelatorioReplay {
        nome_fita: gravada.nome.clone(),
        total_gravadas: gravada_m.interacoes.len(),
        iguais,
        divergentes,
        ausentes,
        novas,
        segredos_mascarados: seg1 + seg2,
        duracao_media_gravada: media(&dur_g),
        duracao_media_atual: media(&dur_a),
        p95_gravada: percentil(&dur_g, 95.0),
        p95_atual: percentil(&dur_a, 95.0),
        impressao_gravada: impressao_digital(gravada),
        impressao_atual: impressao_digital(atual),
        divergencias,
    }
}

pub fn por_metodo(fita: &Fita) -> BTreeMap<String, usize> {
    let mut mapa = BTreeMap::new();
    for i in &fita.interacoes {
        *mapa.entry(i.metodo.clone()).or_insert(0) += 1;
    }
    mapa
}

pub fn por_status(fita: &Fita) -> BTreeMap<u16, usize> {
    let mut mapa = BTreeMap::new();
    for i in &fita.interacoes {
        *mapa.entry(i.status).or_insert(0) += 1;
    }
    mapa
}

fn fmt_ms(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

pub fn relatorio_texto(r: &RelatorioReplay) -> String {
    let mut out = String::new();
    out.push_str(&format!("Fita: {} ({} interações gravadas)\n", r.nome_fita, r.total_gravadas));
    out.push_str(&format!(
        "Replay: {} iguais · {} divergentes · {} ausentes · {} novas\n",
        r.iguais, r.divergentes, r.ausentes, r.novas
    ));
    out.push_str(&format!(
        "Segredos mascarados antes de comparar: {}\n",
        r.segredos_mascarados
    ));
    out.push_str(&format!(
        "Duração média: {} ms → {} ms · p95: {} ms → {} ms\n",
        fmt_ms(r.duracao_media_gravada),
        fmt_ms(r.duracao_media_atual),
        fmt_ms(r.p95_gravada),
        fmt_ms(r.p95_atual)
    ));
    out.push_str(&format!(
        "Impressão digital: {} → {}\n",
        r.impressao_gravada, r.impressao_atual
    ));
    if r.divergencias.is_empty() {
        out.push_str("Nenhuma divergência: o replay bate com a gravação. ▶\n");
    } else {
        out.push_str("Divergências:\n");
        for d in &r.divergencias {
            out.push_str(&format!("  [{:<9}] {:<28} {}\n", d.tipo, d.chave, d.detalhe));
        }
    }
    out
}
