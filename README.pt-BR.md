# ARA 1551 · Campaign Finance Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1551 logo" width="96">

> Cada doação e despesa, em colunas abertas.

## O que faz

Caderno de transparência de campanha: doações x despesas, saldo, doações não identificadas sinalizadas, maior doador, despesas por categoria e nota de transparência (parcela identificada das doações).

- **UI:** donation ledger columns — dark premium dashboard, accent `#a3e635`, trilingual EN/PT/ES with selector and saved preference (English by default).
- **Stack:** Rust, standard library only, zero dependencies, local/private on `127.0.0.1:15510`.

## Demonstração (offline, dados fictícios, data de referência 2026-12-18)

```bash
./bin/ara1551 demo
```

```json
{
  "agent": "ara1551",
  "campaign": "Ana for Council 2026",
  "entries": 7,
  "donations_total": 18300.0,
  "expenses_total": 9100.0,
  "balance": 9200.0,
  "unidentified_total": 800.0,
  "unidentified_count": 1,
  "largest_donor": "Local Bakery Ltd",
  "largest_donation": 10000.0,
  "expense_by_category": {
    "ads": 3100.0,
    "events": 1800.0,
    "printing": 4200.0
  },
  "transparency_score": 96,
  "disclaimer": "Educational ledger over supplied data; not legal advice or an official filing. Verify caps and reporting duties with the electoral authority."
}
```

## Captura de tela

![print](assets/print.png)

## Gráfico gerado pela própria ferramenta

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1551 demo                        # offline demo
./bin/ara1551 ledger exemplo/entries.json   # Entrada de exemplo
./bin/ara1551 grafico assets/grafico.svg  # regenerate chart
./bin/ara1551 serve                       # http://127.0.0.1:15510
./bin/ara1551 --version
make check                               # tests + chart diff + demo + example
```

## API (só local)

- `GET /api/health` → `{"ok":true,"agente":"ara1551","porta":15510}`
- `GET /api/demo` → demo report as JSON
- `POST /api/ledger` → JSON payload in, JSON report out (see `exemplo/entries.json`)

## Testes

`make test` / `make check` — core logic, deterministic chart, trilingual page (same i18n keys in EN/PT/ES, selector, localStorage) and the three READMEs. CI on ubuntu-24.04 runs tests + demo + example + chart diff.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1`, só biblioteca padrão, zero dependências, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Apenas auxílio educacional de planejamento — **não é aconselhamento jurídico** nem fonte oficial. Regras eleitorais, de financiamento de campanha, orçamento, acesso à informação e processo legislativo variam por jurisdição e mudam; tetos, prazos e formulários devem ser confirmados no órgão eleitoral/tribunal/autoridade pública oficial ou com advogado qualificado. Ele raciocina só sobre os dados que você digita; não busca nada e não prova nada sobre o mundo real.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
