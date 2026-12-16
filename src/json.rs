//! JSON manual (só stdlib): parser recursivo completo, serialização e
//! leitura de campos simples do corpo das requisições POST.

use crate::nucleo::{Fita, RelatorioReplay};

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn objeto(&self) -> Option<&Vec<(String, Valor)>> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn avancar(&mut self) -> Option<char> {
        let c = self.espiar();
        if c.is_some() {
            self.pos += 1;
        }
        c
    }
    fn espacos(&mut self) {
        while matches!(self.espiar(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn esperar(&mut self, esperado: char) -> Result<(), String> {
        self.espacos();
        if self.avancar() == Some(esperado) {
            Ok(())
        } else {
            Err(format!("esperava '{esperado}' na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar() {
            Some('{') => {
                self.avancar();
                let mut pares = Vec::new();
                self.espacos();
                if self.espiar() == Some('}') {
                    self.avancar();
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    self.espacos();
                    let chave = self.cadeia()?;
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.espacos();
                    match self.avancar() {
                        Some(',') => continue,
                        Some('}') => break,
                        outro => return Err(format!("esperava ',' ou '}}', achei {outro:?}")),
                    }
                }
                Ok(Valor::Objeto(pares))
            }
            Some('[') => {
                self.avancar();
                let mut itens = Vec::new();
                self.espacos();
                if self.espiar() == Some(']') {
                    self.avancar();
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.espacos();
                    match self.avancar() {
                        Some(',') => continue,
                        Some(']') => break,
                        outro => return Err(format!("esperava ',' ou ']', achei {outro:?}")),
                    }
                }
                Ok(Valor::Lista(itens))
            }
            Some('"') => Ok(Valor::Texto(self.cadeia()?)),
            Some('t') => self.literal("true", Valor::Bool(true)),
            Some('f') => self.literal("false", Valor::Bool(false)),
            Some('n') => self.literal("null", Valor::Nulo),
            Some(c) if c == '-' || c.is_ascii_digit() => self.numero(),
            outro => Err(format!("valor JSON inesperado: {outro:?} na posição {}", self.pos)),
        }
    }
    fn literal(&mut self, texto: &str, valor: Valor) -> Result<Valor, String> {
        for esperado in texto.chars() {
            if self.avancar() != Some(esperado) {
                return Err(format!("literal inválido, esperava '{texto}'"));
            }
        }
        Ok(valor)
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while matches!(self.espiar(), Some(c) if c.is_ascii_digit() || "+-.eE".contains(c)) {
            self.pos += 1;
        }
        let trecho: String = self.chars[inicio..self.pos].iter().collect();
        trecho
            .parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
    fn cadeia(&mut self) -> Result<String, String> {
        if self.avancar() != Some('"') {
            return Err(format!("esperava cadeia na posição {}", self.pos));
        }
        let mut out = String::new();
        loop {
            match self.avancar() {
                None => return Err("cadeia não terminada".to_string()),
                Some('"') => break,
                Some('\\') => match self.avancar() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some('b') => out.push('\u{0008}'),
                    Some('f') => out.push('\u{000c}'),
                    Some('u') => {
                        let mut codigo = 0u32;
                        for _ in 0..4 {
                            let d = self.avancar().and_then(|c| c.to_digit(16))
                                .ok_or("escape \\u inválido")?;
                            codigo = codigo * 16 + d;
                        }
                        // pares substitutos (surrogates) viram o caractere de reposição
                        out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                    }
                    outro => return Err(format!("escape inválido: {outro:?}")),
                },
                Some(c) => out.push(c),
            }
        }
        Ok(out)
    }
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { chars: texto.chars().collect(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.chars.len() {
        return Err(format!("lixo depois do JSON na posição {}", p.pos));
    }
    Ok(v)
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn valor_json(v: &Valor) -> String {
    match v {
        Valor::Nulo => "null".to_string(),
        Valor::Bool(b) => b.to_string(),
        Valor::Num(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Valor::Texto(s) => texto_json(s),
        Valor::Lista(itens) => {
            let partes: Vec<String> = itens.iter().map(valor_json).collect();
            format!("[{}]", partes.join(","))
        }
        Valor::Objeto(pares) => {
            let partes: Vec<String> = pares
                .iter()
                .map(|(k, v)| format!("{}:{}", texto_json(k), valor_json(v)))
                .collect();
            format!("{{{}}}", partes.join(","))
        }
    }
}

/// Lê um campo string de um objeto JSON (corpo de POST). Se o campo for um
/// objeto/lista, devolve a serialização dele — assim a UI pode mandar a
/// fita como texto ou como JSON embutido.
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let v = analisar(corpo).ok()?;
    match v.get(campo)? {
        Valor::Texto(s) => Some(s.clone()),
        outro => Some(valor_json(outro)),
    }
}

fn cabecalhos_json(cabs: &[(String, String)]) -> String {
    let partes: Vec<String> = cabs
        .iter()
        .map(|(k, v)| format!("{}:{}", texto_json(k), texto_json(v)))
        .collect();
    format!("{{{}}}", partes.join(","))
}

pub fn fita_json(f: &Fita) -> String {
    let interacoes: Vec<String> = f
        .interacoes
        .iter()
        .map(|i| {
            format!(
                "{{\"metodo\":{},\"caminho\":{},\"status\":{},\"duracao_ms\":{},\"cabecalhos_req\":{},\"cabecalhos_resp\":{},\"corpo_req\":{},\"corpo_resp\":{}}}",
                texto_json(&i.metodo),
                texto_json(&i.caminho),
                i.status,
                if i.duracao_ms.fract() == 0.0 { format!("{}", i.duracao_ms as i64) } else { format!("{}", i.duracao_ms) },
                cabecalhos_json(&i.cab_req),
                cabecalhos_json(&i.cab_resp),
                texto_json(&i.corpo_req),
                texto_json(&i.corpo_resp),
            )
        })
        .collect();
    format!(
        "{{\"nome\":{},\"gravado_em\":{},\"interacoes\":[{}]}}",
        texto_json(&f.nome),
        texto_json(&f.gravado_em),
        interacoes.join(",")
    )
}

pub fn relatorio_json(r: &RelatorioReplay) -> String {
    let divergencias: Vec<String> = r
        .divergencias
        .iter()
        .map(|d| {
            format!(
                "{{\"chave\":{},\"tipo\":{},\"detalhe\":{}}}",
                texto_json(&d.chave),
                texto_json(d.tipo),
                texto_json(&d.detalhe)
            )
        })
        .collect();
    format!(
        "{{\"fita\":{},\"total_gravadas\":{},\"iguais\":{},\"divergentes\":{},\"ausentes\":{},\"novas\":{},\"segredos_mascarados\":{},\"duracao_media_gravada_ms\":{:.1},\"duracao_media_atual_ms\":{:.1},\"p95_gravada_ms\":{:.1},\"p95_atual_ms\":{:.1},\"impressao_gravada\":{},\"impressao_atual\":{},\"divergencias\":[{}]}}",
        texto_json(&r.nome_fita),
        r.total_gravadas,
        r.iguais,
        r.divergentes,
        r.ausentes,
        r.novas,
        r.segredos_mascarados,
        r.duracao_media_gravada,
        r.duracao_media_atual,
        r.p95_gravada,
        r.p95_atual,
        texto_json(&r.impressao_gravada),
        texto_json(&r.impressao_atual),
        divergencias.join(",")
    )
}
