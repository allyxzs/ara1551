//! Local-only HTTP server on 127.0.0.1:15510 + trilingual page.
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 15510;
pub const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1551 · Campaign Finance Notebook</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:radial-gradient(900px 500px at 85% -10%,#a3e63533,transparent),#0b1020;color:#eef2ff}
.wrap{max-width:1080px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:#ffffff14;border:1px solid #ffffff2a;border-radius:999px;padding:5px;backdrop-filter:blur(8px)}
.pill button{border:0;border-radius:999px;padding:7px 14px;background:transparent;color:#cbd5e1;cursor:pointer;font-weight:700}
.pill button.active{background:#a3e635;color:#0b1020}h1{font-size:clamp(28px,5vw,46px);margin:8px 0 4px}
.sub{color:#aeb9d4;font-size:18px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(320px,100%),1fr));gap:16px;margin-top:18px}
.card{background:linear-gradient(160deg,#ffffff17,#ffffff08);border:1px solid #ffffff24;border-radius:22px;padding:20px;box-shadow:0 18px 50px #0008;backdrop-filter:blur(10px)}
.hero{min-height:230px;display:flex;flex-direction:column;justify-content:space-between;overflow:hidden}
button.run{background:#a3e635;color:#0b1020;border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;font-size:16px}
textarea{width:100%;min-height:190px;background:#070b18;color:#dbeafe;border:1px solid #ffffff2a;border-radius:14px;padding:12px;font-family:ui-monospace,monospace}
.stats{display:flex;flex-wrap:wrap;gap:10px}.stat{background:#ffffff10;border:1px solid #ffffff22;border-radius:16px;padding:12px 16px;min-width:120px}
.stat b{display:block;font-size:30px;color:#a3e635}.stat span{color:#aeb9d4;font-size:13px;word-break:break-word}
pre{white-space:pre-wrap;word-break:break-word;background:#070b18;border-radius:14px;padding:14px;max-height:420px;overflow:auto}
.note{color:#fbbf24}.muted{color:#94a3b8}
.vcard{display:flex;gap:16px;align-items:center;background:linear-gradient(120deg,#a3e63555,#ffffff10);border:1px solid #a3e635;border-radius:16px;padding:18px;position:relative}
.photo{width:74px;height:92px;border-radius:10px;background:radial-gradient(circle at 50% 32%,#e2e8f0 0 17px,transparent 18px),linear-gradient(#38bdf8,#1e3a5f)}
.lines i,.sheet i{display:block;height:10px;border-radius:99px;background:#e2e8f0aa;margin:12px 0;width:180px;max-width:45vw}.lines i.short,.sheet i.short{width:110px}
.stamp{position:absolute;right:16px;top:14px;border:3px solid #a3e635;color:#a3e635;border-radius:8px;padding:2px 10px;font-weight:900;transform:rotate(8deg)}
.ledger div{display:grid;grid-template-columns:34px 1fr 1fr 1fr;gap:10px;padding:13px 4px;border-bottom:1px dashed #ffffff33}.ledger b{color:#a3e635;font-size:22px}.ledger span{height:12px;border-radius:99px;background:#e2e8f066;align-self:center}
.cols{display:flex;gap:14px;align-items:flex-end;height:150px}.col{flex:1;display:flex;flex-direction:column;align-items:center;gap:6px;height:100%;justify-content:flex-end}.col i{display:block;width:100%;border-radius:12px 12px 4px 4px;background:linear-gradient(#a3e635,#1d4ed8)}.donut{width:96px;height:96px;border-radius:50%;background:conic-gradient(#a3e635 0 62%,#334155 62% 100%);-webkit-mask:radial-gradient(circle,transparent 55%,#000 56%);mask:radial-gradient(circle,transparent 55%,#000 56%);margin-top:-110px;margin-left:auto}
.folder{background:linear-gradient(160deg,#a3e63566,#ffffff10);border:1px solid #a3e635;border-radius:8px 18px 18px 18px;padding:26px;position:relative;margin-top:18px}.folder .tab{position:absolute;top:-18px;left:0;width:150px;height:20px;background:#a3e635;border-radius:10px 14px 0 0}.sheet{background:#f8fafc;border-radius:8px;padding:16px}.sheet i{background:#94a3b8}
.seats{display:grid;grid-template-columns:repeat(7,1fr);gap:10px;max-width:420px;margin:auto}.seat{aspect-ratio:1;border-radius:50% 50% 12px 12px;background:#334155}.seat.on{background:#a3e635;box-shadow:0 0 18px #a3e63588}
@media(max-width:560px){.wrap{padding:14px}.donut{display:none}}
</style></head><body><div class="wrap">
<header><div><div class="muted">ARA 1551 · donation ledger columns</div><h1 data-i18n="title"></h1><div class="sub" data-i18n="subtitle"></div></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="grid">
<section class="card hero"><h2 data-i18n="heroTitle"></h2><div class="ledger"><div><b>+</b><span></span><span></span><span></span></div><div><b>−</b><span></span><span></span><span></span></div><div><b>+</b><span></span><span></span><span></span></div></div><p class="muted" data-i18n="demoData"></p></section>
<section class="card"><label data-i18n="inputLabel"></label><textarea id="input">{
 "campaign": "Ana for Council 2026",
 "entries": [
  {
   "kind": "donation",
   "name": "Joao P.",
   "amount": 5000,
   "category": "individual",
   "identified": true,
   "date": "2026-09-02"
  },
  {
   "kind": "donation",
   "name": "Maria L.",
   "amount": 2500,
   "category": "individual",
   "identified": true,
   "date": "2026-09-10"
  },
  {
   "kind": "donation",
   "name": "Anonymous",
   "amount": 800,
   "category": "individual",
   "identified": false,
   "date": "2026-09-12"
  },
  {
   "kind": "donation",
   "name": "Local Bakery Ltd",
   "amount": 10000,
   "category": "company",
   "identified": true,
   "date": "2026-09-15"
  },
  {
   "kind": "expense",
   "name": "Print shop",
   "amount": 4200,
   "category": "printing",
   "identified": true,
   "date": "2026-09-20"
  },
  {
   "kind": "expense",
   "name": "Social ads",
   "amount": 3100,
   "category": "ads",
   "identified": true,
   "date": "2026-09-25"
  },
  {
   "kind": "expense",
   "name": "Venue rental",
   "amount": 1800,
   "category": "events",
   "identified": true,
   "date": "2026-10-01"
  }
 ]
}</textarea>
<p><button class="run" id="run" data-i18n="run"></button></p><p class="muted" data-i18n="localNote"></p></section>
</div>
<section class="card" style="margin-top:16px"><h2 data-i18n="result"></h2><div class="stats" id="stats"></div>
<h3 data-i18n="details"></h3><pre id="out">…</pre><p class="note" data-i18n="disclaimer"></p></section>
</div><script>
const I18N={"en": {"title": "ARA 1551 · Campaign Finance Notebook", "subtitle": "Every donation and expense, in open columns.", "heroTitle": "Donation ledger columns", "run": "Run analysis", "demoData": "Demo data (fictional, offline)", "result": "Result", "details": "Full details (JSON)", "localNote": "Local & private: runs only on 127.0.0.1, no external network, no telemetry.", "disclaimer": "Honest legal note: educational planning aid only — not legal advice and not an official source. Rules vary by jurisdiction and change; verify with the official electoral, court or public authority, or a qualified lawyer.", "inputLabel": "Input (JSON) — edit and run", "error": "Could not run: check the JSON input."}, "pt": {"title": "ARA 1551 · Campaign Finance Notebook", "subtitle": "Cada doação e despesa, em colunas abertas.", "heroTitle": "Colunas do livro de doações", "run": "Executar análise", "demoData": "Dados de demonstração (fictícios, offline)", "result": "Resultado", "details": "Detalhes completos (JSON)", "localNote": "Local e privado: roda só em 127.0.0.1, sem rede externa, sem telemetria.", "disclaimer": "Ressalva jurídica honesta: apenas auxílio educacional de planejamento — não é aconselhamento jurídico nem fonte oficial. As regras variam por jurisdição e mudam; confirme no órgão eleitoral, tribunal ou autoridade pública oficial, ou com advogado qualificado.", "inputLabel": "Entrada (JSON) — edite e execute", "error": "Não foi possível executar: confira o JSON de entrada."}, "es": {"title": "ARA 1551 · Campaign Finance Notebook", "subtitle": "Cada donación y gasto, en columnas abiertas.", "heroTitle": "Columnas del libro de donaciones", "run": "Ejecutar análisis", "demoData": "Datos de demostración (ficticios, sin conexión)", "result": "Resultado", "details": "Detalles completos (JSON)", "localNote": "Local y privado: funciona solo en 127.0.0.1, sin red externa, sin telemetría.", "disclaimer": "Nota jurídica honesta: solo ayuda educativa de planificación — no es asesoramiento legal ni fuente oficial. Las reglas varían por jurisdicción y cambian; verifique en la autoridad electoral, judicial o pública oficial, o con un abogado cualificado.", "inputLabel": "Entrada (JSON) — edite y ejecute", "error": "No se pudo ejecutar: revise el JSON de entrada."}};let lang=localStorage.getItem("ara1551-lang")||"en";if(!I18N[lang])lang="en";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=I18N[lang][el.dataset.i18n]||el.textContent});document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("active",b.dataset.lang===lang)})}
document.querySelectorAll("[data-lang]").forEach(function(b){b.onclick=function(){lang=b.dataset.lang;localStorage.setItem("ara1551-lang",lang);apply()}});
async function run(){try{const payload=JSON.parse(document.getElementById("input").value);const r=await fetch("/api/ledger",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)});const data=await r.json();
document.getElementById("out").textContent=JSON.stringify(data,null,2);const s=document.getElementById("stats");s.innerHTML="";
Object.keys(data).forEach(function(k){const v=data[k];if(typeof v==="number"||typeof v==="boolean"){const d=document.createElement("div");d.className="stat";d.innerHTML="<b></b><span></span>";d.querySelector("b").textContent=String(v);d.querySelector("span").textContent=k;s.appendChild(d)}});}
catch(e){document.getElementById("out").textContent=I18N[lang].error}}
document.getElementById("run").onclick=run;apply();run();
</script></body></html>
"#;

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1551 at http://127.0.0.1:{} (local only)", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream { let _ = handle(&mut s); }
    }
    Ok(())
}
fn handle(s: &mut std::net::TcpStream) -> std::io::Result<()> {
    let mut buf = vec![0u8; 65536];
    let n = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let mut parts = req.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let mut body = parts.next().unwrap_or("").to_string();
    let content_len: usize = head.lines().find_map(|l| {
        let l = l.to_lowercase();
        l.strip_prefix("content-length:").and_then(|v| v.trim().parse().ok())
    }).unwrap_or(0);
    while body.len() < content_len {
        let m = s.read(&mut buf)?;
        if m == 0 { break; }
        body.push_str(&String::from_utf8_lossy(&buf[..m]));
    }
    let first = head.lines().next().unwrap_or("");
    let (code, ctype, payload) = if first.starts_with("GET / ") {
        (200, "text/html; charset=utf-8", PAGE.to_string())
    } else if first.starts_with("GET /api/health") {
        (200, "application/json", format!("{{\"ok\":true,\"agente\":\"ara1551\",\"porta\":{}}}", PORT))
    } else if first.starts_with("GET /api/demo") {
        let p = crate::json::parse(crate::core::demo_json()).unwrap();
        (200, "application/json", crate::core::report_json(&crate::core::analyze(&p).unwrap()))
    } else if first.starts_with("POST /api/ledger") {
        match crate::json::parse(&body).and_then(|p| crate::core::analyze(&p)) {
            Ok(r) => (200, "application/json", crate::core::report_json(&r)),
            Err(e) => (400, "application/json", format!("{{\"error\":{}}}", crate::json::esc(&e))),
        }
    } else { (404, "application/json", "{\"error\":\"not found\"}".to_string()) };
    let resp = format!("HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, payload.len(), payload);
    s.write_all(resp.as_bytes())
}
