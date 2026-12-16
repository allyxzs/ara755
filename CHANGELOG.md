# Changelog

## 1.0.0 — 2026-12-16

- Lançamento inicial do ARA 755 · Gravador de APIs (família 7xx,
  Engenharia & Qualidade).
- Fitas de interações em JSON (método, caminho, status, duração,
  cabeçalhos e corpos de requisição/resposta) com parser JSON próprio em
  Rust, só stdlib, nenhuma crate externa.
- Máscara de segredos: cabeçalhos sensíveis (`Authorization`, `Cookie`,
  `X-Api-Key`…) e campos sensíveis do corpo (`senha`, `token`, `cvv`…)
  viram `***` antes de comparar ou compartilhar a fita.
- Replay com diff: iguais, divergentes (status/corpo/cabeçalho), ausentes
  e novas; duração média e p95 dos dois lados; impressão digital FNV-1a
  da fita mascarada.
- CLI: `demo`, `reproduzir <gravada> <atual> [--json]` (sai 2 se
  divergir), `mascarar <fita>`, `grafico`, `serve`, `--version`, `--help`.
- Interface web-objeto: gravador de rolo de estúdio com carretéis
  abertos, VU meter e transporte REC/PLAY/STOP em http://127.0.0.1:7550/.
- API JSON local: `GET /api/health`, `GET /api/demo`,
  `POST /api/reproduzir`, `POST /api/mascarar`.
- `assets/grafico.svg` gerado pelo próprio código, determinístico.
