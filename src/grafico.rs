//! grafico.svg gerado pelo próprio código: o gravador de rolo com as
//! durações de cada interação da fita e os marcadores de divergência.
//! Determinístico byte a byte.

use crate::exemplo::{fita_atual_demo, fita_demo, replay_demo};
use crate::nucleo::RelatorioReplay;

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    grafico_de(&replay_demo())
}

pub fn grafico_de(r: &RelatorioReplay) -> String {
    let gravada = fita_demo();
    let atual = fita_atual_demo();
    let maximo = gravada
        .interacoes
        .iter()
        .chain(atual.interacoes.iter())
        .map(|i| i.duracao_ms)
        .fold(1.0f64, f64::max);
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n");
    svg.push_str("<rect width=\"820\" height=\"460\" fill=\"#201a14\"/>\n");
    // painel do gravador de rolo
    svg.push_str("<rect x=\"30\" y=\"26\" width=\"760\" height=\"408\" rx=\"14\" fill=\"#3a2f22\" stroke=\"#171208\" stroke-width=\"3\"/>\n");
    svg.push_str("<rect x=\"46\" y=\"42\" width=\"728\" height=\"376\" rx=\"10\" fill=\"#4a3b28\"/>\n");
    // os dois carretéis
    for (cx, rotulo) in [(190.0, "GRAVADA"), (630.0, "REPLAY")] {
        svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"150\" r=\"86\" fill=\"#2a2118\" stroke=\"#c8b28a\" stroke-width=\"4\"/>\n"));
        svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"150\" r=\"58\" fill=\"none\" stroke=\"#6e5636\" stroke-width=\"16\"/>\n"));
        for k in 0..3 {
            let ang = (k as f64) * std::f64::consts::TAU / 3.0 + 0.5;
            let x = cx + 44.0 * ang.cos();
            let y = 150.0 + 44.0 * ang.sin();
            svg.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"17\" fill=\"#171208\" stroke=\"#c8b28a\" stroke-width=\"2\"/>\n"));
        }
        svg.push_str(&format!("<circle cx=\"{cx}\" cy=\"150\" r=\"11\" fill=\"#c8b28a\"/>\n"));
        svg.push_str(&format!("<text x=\"{cx}\" y=\"258\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" letter-spacing=\"4\" fill=\"#e8d9b8\">{rotulo}</text>\n"));
    }
    // fita passando pelas cabeças
    svg.push_str("<path d=\"M190 236 L330 292 L490 292 L630 236\" fill=\"none\" stroke=\"#120d08\" stroke-width=\"7\"/>\n");
    svg.push_str("<rect x=\"368\" y=\"278\" width=\"84\" height=\"30\" rx=\"5\" fill=\"#8a8f94\" stroke=\"#565b60\" stroke-width=\"2\"/>\n");
    svg.push_str("<text x=\"410\" y=\"298\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"13\" fill=\"#171208\">CABEÇA</text>\n");
    // título e placar
    svg.push_str("<text x=\"410\" y=\"76\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#f2e4c4\">ARA 755 · Gravador de APIs</text>\n");
    svg.push_str(&format!(
        "<text x=\"410\" y=\"102\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"15\" fill=\"#c8b28a\">{} iguais · {} divergentes · {} ausentes · {} novas · {} segredos mascarados</text>\n",
        r.iguais, r.divergentes, r.ausentes, r.novas, r.segredos_mascarados
    ));
    // barras de duração por interação (gravada x atual)
    let base_y = 402.0;
    let largura = 640.0 / gravada.interacoes.len().max(1) as f64;
    for (idx, interacao) in gravada.interacoes.iter().enumerate() {
        let x = 90.0 + idx as f64 * largura;
        let altura_g = 8.0 + 52.0 * interacao.duracao_ms / maximo;
        svg.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{altura_g:.1}\" fill=\"#c8b28a\"/>\n",
            base_y - altura_g,
            largura * 0.34
        ));
        if let Some(par) = atual.interacoes.iter().find(|a| a.chave() == interacao.chave()) {
            let altura_a = 8.0 + 52.0 * par.duracao_ms / maximo;
            svg.push_str(&format!(
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{altura_a:.1}\" fill=\"#b3392e\"/>\n",
                x + largura * 0.4,
                base_y - altura_a,
                largura * 0.34
            ));
        }
        let divergiu = r.divergencias.iter().any(|d| d.chave == interacao.chave());
        if divergiu {
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"15\" fill=\"#e0655a\">✕</text>\n",
                x + largura * 0.37,
                base_y - altura_g - 8.0
            ));
        }
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"418\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"10\" fill=\"#e8d9b8\">{}</text>\n",
            x + largura * 0.37,
            escapar(&interacao.caminho)
        ));
    }
    svg.push_str("<text x=\"90\" y=\"338\" font-family=\"monospace\" font-size=\"12\" fill=\"#c8b28a\">■ duração gravada</text>\n");
    svg.push_str("<text x=\"250\" y=\"338\" font-family=\"monospace\" font-size=\"12\" fill=\"#e0655a\">■ duração no replay · ✕ divergiu</text>\n");
    svg.push_str("</svg>\n");
    svg
}
