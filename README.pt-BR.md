<p align="center"><img src="assets/demo.gif" alt="ARA 1435 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1435 logo" width="120"></p>

# ARA 1435 — Spectrum Explorer

**Deslize pelo espectro eletromagnético — banda, energia do fóton e o telescópio certo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1435/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1435 explora o espectro eletromagnético: dado comprimento de onda ou frequência, identifica a banda (rádio a gama), energia do fóton, se a atmosfera deixa passar e qual tipo de telescópio a observa.

- spectrum band ruler — dark premium glass dashboard, accent `#facc15`
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo
- Rust standard library only, zero dependencies

## Interface

![ARA 1435](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, standard library only, no external crates)

```bash
./bin/ara1435 demo
./bin/ara1435 explore exemplo/ondas.json
./bin/ara1435 grafico assets/grafico.svg
./bin/ara1435 serve   # http://127.0.0.1:14350
make check
```

## Demo determinística

```text
ARA 1435 — Spectrum Explorer (demo, 2026-12-18)
- HI 21 cm line      radio      lambda   2.110e-1 m  f    1.421e9 Hz    5.876e-6 eV  transparent window
- CMB peak           microwave  lambda   1.900e-3 m  f   1.578e11 Hz    6.525e-4 eV  partial windows
- thermal infrared   infrared   lambda   1.000e-5 m  f   2.998e13 Hz    1.240e-1 eV  partial windows
- green light        visible    lambda   5.000e-7 m  f   5.996e14 Hz     2.480e0 eV  transparent window
- ultraviolet        ultraviolet lambda   2.000e-7 m  f   1.499e15 Hz     6.199e0 eV  mostly blocked
- X-ray              x-ray      lambda   1.000e-9 m  f   2.998e17 Hz     1.240e3 eV  blocked
- gamma ray          gamma      lambda  1.000e-12 m  f   2.998e20 Hz     1.240e6 eV  blocked
7 bands · radio to gamma · visible 2.48 eV
```

## Entrada de exemplo

See [`exemplo/`](exemplo/) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1435","porta":14350}` |
| GET | `/api/demo` | demo determinística |
| POST | `/api/explore` | cálculo principal |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

Limites de banda educacionais são convenções que variam por área; não substitui a documentação dos instrumentos.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
