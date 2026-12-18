# ARA 1551 · Campaign Finance Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1551 logo" width="96">

> Cada donación y gasto, en columnas abiertas.

## Qué hace

Cuaderno de transparencia de campaña: donaciones frente a gastos, saldo, donaciones no identificadas señaladas, mayor donante, gastos por categoría y nota de transparencia.

- **UI:** donation ledger columns — dark premium dashboard, accent `#a3e635`, trilingual EN/PT/ES with selector and saved preference (English by default).
- **Stack:** Rust, standard library only, zero dependencies, local/private on `127.0.0.1:15510`.

## Demostración (sin conexión, datos ficticios, fecha de referencia 2026-12-18)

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

## Captura de pantalla

![print](assets/print.png)

## Gráfico generado por la propia herramienta

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1551 demo                        # offline demo
./bin/ara1551 ledger exemplo/entries.json   # Entrada de ejemplo
./bin/ara1551 grafico assets/grafico.svg  # regenerate chart
./bin/ara1551 serve                       # http://127.0.0.1:15510
./bin/ara1551 --version
make check                               # tests + chart diff + demo + example
```

## API (solo local)

- `GET /api/health` → `{"ok":true,"agente":"ara1551","porta":15510}`
- `GET /api/demo` → demo report as JSON
- `POST /api/ledger` → JSON payload in, JSON report out (see `exemplo/entries.json`)

## Pruebas

`make test` / `make check` — core logic, deterministic chart, trilingual page (same i18n keys in EN/PT/ES, selector, localStorage) and the three READMEs. CI on ubuntu-24.04 runs tests + demo + example + chart diff.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1`, solo biblioteca estándar, cero dependencias, sin red externa, sin CDN, sin telemetría. Sus datos nunca salen de su máquina.

## Límites honestos

Solo ayuda educativa de planificación — **no es asesoramiento legal** ni fuente oficial. Las normas electorales, de financiación de campañas, presupuesto, acceso a la información y proceso legislativo varían por jurisdicción y cambian; topes, plazos y formularios deben verificarse en la autoridad electoral/judicial/pública oficial o con un abogado cualificado. Razona solo sobre los datos que usted escribe; no busca nada ni prueba nada sobre el mundo real.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
