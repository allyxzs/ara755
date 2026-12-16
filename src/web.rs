//! Servidor web local (só 127.0.0.1) e a página-objeto: o gravador de
//! rolo de estúdio, com carretéis abertos, fita passando pelas cabeças,
//! VU meter e botões REC/PLAY/STOP. Sem CDN, sem fonte externa.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::{replay_demo, FITA_ATUAL_DEMO, FITA_DEMO};
use crate::json::{campo_string, fita_json, relatorio_json};
use crate::nucleo::{analisar_fita, mascarar_fita, reproduzir};

pub const PORTA_PADRAO: u16 = 7550;
const JSON: &str = "application/json; charset=utf-8";
const HTML: &str = "text/html; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 755 · Gravador de APIs — estúdio em http://127.0.0.1:{}/ (Ctrl+C para parar a fita)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 2_097_152 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let texto = String::from_utf8_lossy(&dados);
    let primeira = texto.lines().next().unwrap_or("");
    let mut partes = primeira.split_whitespace();
    let metodo = partes.next().unwrap_or("GET");
    let caminho = partes.next().unwrap_or("/");
    let corpo = match texto.find("\r\n\r\n") {
        Some(pos) => &texto[pos + 4..],
        None => "",
    };
    let (status, tipo, resposta) = rotear(metodo, caminho, corpo);
    let razao = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "OK",
    };
    let cabecalho = format!(
        "HTTP/1.1 {status} {razao}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resposta.len()
    );
    s.write_all(cabecalho.as_bytes())?;
    s.write_all(resposta.as_bytes())?;
    s.flush()
}

/// Roteador puro (testável sem socket).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    let caminho = caminho.split('?').next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => (200, HTML, pagina()),
        ("GET", "/api/health") => (
            200,
            JSON,
            format!(
                "{{\"ok\":true,\"agente\":\"ara755\",\"nome\":\"Gravador de APIs\",\"porta\":{PORTA_PADRAO}}}"
            ),
        ),
        ("GET", "/api/demo") => (200, JSON, relatorio_json(&replay_demo())),
        ("POST", "/api/reproduzir") => {
            let (Some(gravada_txt), Some(atual_txt)) =
                (campo_string(corpo, "gravada"), campo_string(corpo, "atual"))
            else {
                return erro400("envie {\"gravada\": \"<fita JSON>\", \"atual\": \"<fita JSON>\"}");
            };
            match (analisar_fita(&gravada_txt), analisar_fita(&atual_txt)) {
                (Ok(g), Ok(a)) => (200, JSON, relatorio_json(&reproduzir(&g, &a))),
                (Err(e), _) => erro400(&format!("fita gravada inválida: {e}")),
                (_, Err(e)) => erro400(&format!("fita atual inválida: {e}")),
            }
        }
        ("POST", "/api/mascarar") => {
            let Some(fita_txt) = campo_string(corpo, "fita") else {
                return erro400("envie {\"fita\": \"<fita JSON>\"}");
            };
            match analisar_fita(&fita_txt) {
                Ok(f) => {
                    let (mascarada, quantos) = mascarar_fita(&f);
                    (
                        200,
                        JSON,
                        format!(
                            "{{\"segredos_mascarados\":{quantos},\"fita\":{}}}",
                            fita_json(&mascarada)
                        ),
                    )
                }
                Err(e) => erro400(&format!("fita inválida: {e}")),
            }
        }
        (_, "/") | (_, "/api/health") | (_, "/api/demo") | (_, "/api/reproduzir")
        | (_, "/api/mascarar") => (
            405,
            JSON,
            "{\"erro\":\"método não permitido nesta rota\"}".to_string(),
        ),
        _ => (404, JSON, "{\"erro\":\"rota não encontrada\"}".to_string()),
    }
}

fn erro400(mensagem: &str) -> (u16, &'static str, String) {
    (
        400,
        JSON,
        format!("{{\"erro\":{}}}", crate::json::texto_json(mensagem)),
    )
}

pub fn pagina() -> String {
    PAGINA
        .replace("__FITA_DEMO__", &escapar_textarea(FITA_DEMO))
        .replace("__FITA_ATUAL__", &escapar_textarea(FITA_ATUAL_DEMO))
}

fn escapar_textarea(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 755 · Gravador de APIs — o gravador de rolo do estúdio</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family: Georgia, 'Times New Roman', serif; color:#f2e4c4;
         background: #171208; }
  /* ---------- o deck do gravador de rolo ---------- */
  .deck { max-width: 1080px; margin: 26px auto 0; padding: 30px 36px 24px;
          background: linear-gradient(#4a3b28, #3a2f22);
          border: 3px solid #0d0904; border-radius: 16px;
          box-shadow: inset 0 0 0 2px #6e5636, 0 18px 40px rgba(0,0,0,.6); }
  .placa { text-align:center; }
  .placa h1 { margin:0; font-size:34px; letter-spacing:.04em; color:#f2e4c4; }
  .placa p { margin:6px 0 0; font-family:monospace; font-size:14px; color:#c8b28a;
             letter-spacing:.12em; }
  .carreteis { position:relative; display:flex; justify-content:space-between;
               padding: 26px 70px 0; }
  .carretel { width:230px; height:230px; border-radius:50%; position:relative;
              background: radial-gradient(circle, #2a2118 0 34%, #171208 35% 62%, #2a2118 63% 100%);
              border:5px solid #c8b28a; box-shadow: 0 8px 18px rgba(0,0,0,.55);
              animation: gira 7s linear infinite; }
  .carretel.direito { animation-duration: 4.5s; }
  .carretel i { position:absolute; width:52px; height:52px; border-radius:50%;
                background:#0d0904; border:3px solid #c8b28a; }
  .carretel i:nth-child(1) { left:50%; top:16px; transform:translateX(-50%); }
  .carretel i:nth-child(2) { left:26px; bottom:34px; }
  .carretel i:nth-child(3) { right:26px; bottom:34px; }
  .carretel b { position:absolute; left:50%; top:50%; width:34px; height:34px;
                transform:translate(-50%,-50%); border-radius:50%;
                background:#c8b28a; border:3px solid #6e5636; }
  @keyframes gira { to { transform: rotate(360deg); } }
  .rotulo { text-align:center; font-family:monospace; letter-spacing:.35em;
            color:#e8d9b8; margin-top:12px; font-size:13px; }
  .fita { height:9px; margin: 6px 130px 0; background:#120d08;
          border-top:2px solid #3a2f22; border-bottom:2px solid #3a2f22; }
  .cabecas { display:flex; justify-content:center; gap:14px; margin-top:14px; }
  .cabecas span { background:linear-gradient(#a7adb3,#787e84); color:#171208;
                  font-family:monospace; font-size:12px; padding:8px 14px;
                  border-radius:5px; border:2px solid #565b60; }
  /* VU meter */
  .vu { width:300px; margin:20px auto 0; background:#f2e4c4; color:#3a2f22;
        border:3px solid #171208; border-radius:8px; padding:10px 16px 6px;
        text-align:center; font-family:monospace; }
  .vu .agulha { height:34px; position:relative; overflow:hidden;
        background: repeating-linear-gradient(90deg, transparent 0 28px, #b39b6d 28px 29px); }
  .vu .agulha i { position:absolute; left:50%; bottom:-6px; width:3px; height:40px;
        background:#b3392e; transform-origin:bottom center;
        animation: vu 1.6s ease-in-out infinite alternate; }
  @keyframes vu { from { transform: rotate(-38deg); } to { transform: rotate(30deg); } }
  .transporte { display:flex; justify-content:center; gap:16px; margin-top:20px; }
  .transporte button { font-family:monospace; font-size:16px; letter-spacing:.1em;
        padding:12px 26px; border-radius:8px; border:3px solid #0d0904; cursor:pointer;
        background:linear-gradient(#e8d9b8,#c8b28a); color:#2a2118;
        box-shadow:0 4px 0 #0d0904; }
  .transporte button:active { transform:translateY(3px); box-shadow:0 1px 0 #0d0904; }
  .transporte .rec { color:#8f1d14; }
  /* ---------- as fitas (textareas) e o relatório ---------- */
  .mesa { max-width:1080px; margin:22px auto 40px; padding:0 6px;
          display:grid; grid-template-columns:1fr 1fr; gap:18px; }
  .caixa-fita { background:#241b10; border:2px solid #6e5636; border-radius:10px;
                padding:14px 16px; }
  .caixa-fita h2 { margin:0 0 8px; font-family:monospace; font-size:14px;
                   letter-spacing:.25em; color:#c8b28a; }
  textarea { width:100%; height:240px; background:#120d08; color:#e8d9b8;
             border:1px solid #6e5636; border-radius:6px; padding:10px;
             font-family:monospace; font-size:12px; }
  .relatorio { grid-column:1 / -1; background:#f2e4c4; color:#2a2118;
               border-radius:10px; padding:18px 22px; border:3px solid #171208; }
  .relatorio h2 { margin:0 0 6px; font-size:22px; }
  .placar { font-family:monospace; font-size:15px; }
  .relatorio ul { margin:10px 0 0; padding-left:20px; }
  .relatorio li { margin:5px 0; font-family:monospace; font-size:13.5px; }
  .tipo { display:inline-block; min-width:92px; font-weight:bold; }
  .status,.corpo,.cabecalho { color:#8f1d14; }
  .ausente { color:#8a5a00; } .nova { color:#33566e; }
  footer { text-align:center; color:#8a744e; font-family:monospace;
           font-size:13px; padding-bottom:34px; }
  @media (max-width: 820px) { .mesa { grid-template-columns:1fr; }
    .carreteis { padding:20px 6px 0; } .carretel { width:150px; height:150px; } }
</style>
</head>
<body>
  <section class="deck">
    <div class="placa">
      <h1>ARA 755 · Gravador de APIs</h1>
      <p>TRÁFEGO GRAVADO E REPRODUZIDO · 127.0.0.1:7550 · SÓ NESTA SALA</p>
    </div>
    <div class="carreteis">
      <div><div class="carretel" id="carretel-esq"><i></i><i></i><i></i><b></b></div>
           <div class="rotulo">FITA GRAVADA</div></div>
      <div><div class="carretel direito" id="carretel-dir"><i></i><i></i><i></i><b></b></div>
           <div class="rotulo">REPLAY</div></div>
    </div>
    <div class="fita"></div>
    <div class="cabecas"><span>APAGA</span><span>GRAVA</span><span>REPRODUZ</span></div>
    <div class="vu"><div class="agulha"><i></i></div> VU · divergências</div>
    <div class="transporte">
      <button class="rec" id="btn-rec">● REC mascarar</button>
      <button id="btn-play">▶ PLAY reproduzir</button>
      <button id="btn-stop">■ STOP</button>
    </div>
  </section>

  <section class="mesa">
    <div class="caixa-fita"><h2>FITA GRAVADA (JSON)</h2>
      <textarea id="gravada">__FITA_DEMO__</textarea></div>
    <div class="caixa-fita"><h2>FITA ATUAL / REPLAY (JSON)</h2>
      <textarea id="atual">__FITA_ATUAL__</textarea></div>
    <div class="relatorio" id="relatorio">
      <h2>Relatório da sessão</h2>
      <p class="placar">Aperte ▶ PLAY para reproduzir a fita gravada contra a atual.
      Segredos (Authorization, Cookie, senha, token…) são mascarados dos dois
      lados antes de comparar — rotação de token não vira divergência.</p>
    </div>
  </section>
  <footer>local e privado · sem rede externa · sem telemetria · Rust só stdlib</footer>
<script>
  const rel = document.getElementById('relatorio');
  function esc(s){return String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;');}
  document.getElementById('btn-play').onclick = async () => {
    const r = await fetch('/api/reproduzir', {method:'POST',
      headers:{'Content-Type':'application/json'},
      body: JSON.stringify({gravada: document.getElementById('gravada').value,
                            atual: document.getElementById('atual').value})});
    const d = await r.json();
    if (!r.ok) { rel.innerHTML = '<h2>Fita enrolada</h2><p class="placar">'+esc(d.erro)+'</p>'; return; }
    let html = '<h2>Relatório da sessão — '+esc(d.fita)+'</h2>'
      + '<p class="placar">'+d.iguais+' iguais · '+d.divergentes+' divergentes · '
      + d.ausentes+' ausentes · '+d.novas+' novas · '
      + d.segredos_mascarados+' segredos mascarados<br>'
      + 'duração média '+d.duracao_media_gravada_ms+' ms → '+d.duracao_media_atual_ms+' ms'
      + ' · impressão '+d.impressao_gravada+' → '+d.impressao_atual+'</p>';
    if (d.divergencias.length) {
      html += '<ul>' + d.divergencias.map(function(x){
        return '<li><span class="tipo '+x.tipo+'">['+x.tipo+']</span> '
             + esc(x.chave)+' — '+esc(x.detalhe)+'</li>'; }).join('') + '</ul>';
    } else { html += '<p class="placar">Nenhuma divergência: o replay bate com a gravação.</p>'; }
    rel.innerHTML = html;
  };
  document.getElementById('btn-rec').onclick = async () => {
    const r = await fetch('/api/mascarar', {method:'POST',
      headers:{'Content-Type':'application/json'},
      body: JSON.stringify({fita: document.getElementById('gravada').value})});
    const d = await r.json();
    if (!r.ok) { rel.innerHTML = '<h2>Fita enrolada</h2><p class="placar">'+esc(d.erro)+'</p>'; return; }
    document.getElementById('gravada').value = JSON.stringify(d.fita, null, 2);
    rel.innerHTML = '<h2>REC — fita mascarada</h2><p class="placar">'
      + d.segredos_mascarados + ' segredos viraram *** na fita gravada. '
      + 'Agora ela pode ir para o repositório sem vazar credencial.</p>';
  };
  document.getElementById('btn-stop').onclick = () => {
    document.querySelectorAll('.carretel').forEach(function(c){
      c.style.animationPlayState = c.style.animationPlayState === 'paused' ? 'running' : 'paused';
    });
  };
</script>
</body>
</html>
"##;
