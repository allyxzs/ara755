# ARA 755 · Gravador de APIs

![Demonstração do gravador de rolo reproduzindo a fita](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="Logo do ARA 755: gravador de rolo com dois carretéis">

> **Tráfego gravado e reproduzido** — grave uma fita de requisições e
> respostas, mascare os segredos e aperte ▶ PLAY depois de cada deploy:
> o que mudou aparece na hora, sem vazar credencial nenhuma.

Ferramenta **local e privada** da família ARA 7xx (Engenharia &
Qualidade), escrita em Rust só com a biblioteca padrão — nenhuma crate
externa, nenhuma rede externa, sem contas e sem telemetria. O servidor
escuta apenas em `127.0.0.1:7550`.

## O que faz

- **Fitas de interações em JSON**: método, caminho, status, duração,
  cabeçalhos e corpos de requisição/resposta (`exemplo/fita.json`).
- **Máscara de segredos** antes de comparar ou compartilhar: cabeçalhos
  sensíveis (`Authorization`, `Cookie`, `Set-Cookie`, `X-Api-Key`,
  `X-Auth-Token`…) e campos sensíveis do corpo (`senha`, `password`,
  `token`, `secret`, `api_key`, `cvv`…) viram `***`.
- **Replay com diff**: reproduz a fita gravada contra uma gravação atual
  e classifica cada interação como igual, divergente (status, corpo ou
  cabeçalho), ausente ou nova. Cabeçalhos voláteis (`Date`,
  `X-Request-Id`, `Content-Length`, `ETag`) são ignorados — e como os
  segredos são mascarados dos dois lados, **rotação de token não vira
  divergência**.
- **Estatísticas da sessão**: duração média e p95 da gravação e do
  replay, contagens por método/status e impressão digital FNV-1a da
  fita mascarada (estável entre execuções, sensível a qualquer mudança).
- **Interface-objeto**: um gravador de rolo de estúdio — carretéis
  abertos girando, fita passando pelas cabeças APAGA/GRAVA/REPRODUZ,
  VU meter e transporte ● REC / ▶ PLAY / ■ STOP.

## Demonstração

`./bin/ara755 demo` reproduz a fita de exemplo (loja fictícia, dados
fixos, offline) contra o "replay de hoje":

```text
ARA 755 · Gravador de APIs — sessão de demonstração (▶ PLAY)
Fita: loja-exemplo — gravação de referência (6 interações gravadas)
Replay: 2 iguais · 3 divergentes · 1 ausentes · 1 novas
Segredos mascarados antes de comparar: 7
Duração média: 83,8 ms → 54,5 ms · p95: 310,0 ms → 140,0 ms
Impressão digital: a134f8a49e1c5a43 → b0e4accb540f5e9c
Divergências:
  [corpo    ] GET /produtos                corpo mudou: [{"id":1,"nome":"cadeira","preco":349.9},… ⇒ [{"id":1,"nome":"cadeira","preco":379.9},…
  [status   ] POST /pedidos                status 201 → 200
  [cabecalho] POST /pedidos                cabeçalho location: /pedidos/501 → /pedidos/502
  [ausente  ] DELETE /carrinho/9           gravada com status 204, não apareceu no replay
  [status   ] GET /relatorios/vendas       status 500 → 200
  [corpo    ] GET /relatorios/vendas       corpo mudou: {"erro":"timeout no banco de relatórios"} ⇒ {"total":15230.5,"pedidos":87}
  [nova     ] GET /promocoes               apareceu no replay com status 200, não estava na fita
```

![Print do gravador de rolo](assets/print.png)

![Gráfico do replay gerado pelo próprio código](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Sem dependências para baixar.

```sh
./bin/ara755 demo                                   # replay da demonstração
./bin/ara755 reproduzir exemplo/fita.json exemplo/fita-atual.json
./bin/ara755 reproduzir exemplo/fita.json exemplo/fita-atual.json --json
./bin/ara755 mascarar exemplo/fita.json             # fita sem segredos (stdout)
./bin/ara755 grafico                                # regenera assets/grafico.svg
./bin/ara755 serve                                  # http://127.0.0.1:7550/
make check                                          # testes + gráfico byte a byte
```

`reproduzir` sai com código **2** quando há divergência — dá para usar
como trava em script/CI local.

### Formato da fita

```json
{
  "nome": "minha-api — referência",
  "gravado_em": "2026-12-16T01:45:00-03:00",
  "interacoes": [
    {"metodo": "GET", "caminho": "/produtos", "status": 200, "duracao_ms": 42,
     "cabecalhos_req": {"Accept": "application/json"},
     "cabecalhos_resp": {"Content-Type": "application/json"},
     "corpo_req": "", "corpo_resp": "[{\"id\":1}]"}
  ]
}
```

## API local (JSON)

| Rota | O que faz |
| --- | --- |
| `GET /api/health` | `{"ok":true,"agente":"ara755","nome":"Gravador de APIs","porta":7550}` |
| `GET /api/demo` | relatório do replay de demonstração |
| `POST /api/reproduzir` | `{"gravada": "<fita JSON>", "atual": "<fita JSON>"}` → relatório do diff |
| `POST /api/mascarar` | `{"fita": "<fita JSON>"}` → fita mascarada + quantos segredos |

## Testes

```sh
cargo test        # 12 testes de integração
make check        # testes + grafico.svg conferido byte a byte + demo
```

Os testes cobrem o parser JSON próprio, a máscara de cabeçalhos e
corpos, rotação de token sem divergência, replay idêntico/vazio,
estatísticas e impressão digital, gráfico determinístico, as rotas do
servidor (health/demo/POST/página/404/405) e a CLI.

## Privacidade

Tudo roda na sua máquina: fitas são arquivos locais, o servidor escuta
só em `127.0.0.1`, nada é enviado para a nuvem e não há telemetria.
Mesmo assim, trate fita gravada como material sensível: rode
`ara755 mascarar` antes de commitar ou compartilhar — a máscara cobre
os campos e cabeçalhos sensíveis conhecidos, mas quem conhece o seu
tráfego é você.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
