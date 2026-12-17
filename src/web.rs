//! Local HTTP server (std TcpListener) + trilingual page.
use std::io::{Read, Write};
use std::net::TcpListener;
use crate::json;
use crate::nucleo::{demo_json, result_json, Scenario};

pub const PORT: u16 = 10590;

pub const PAGE: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Recycling Lab — ARA 1059</title>
<style>
:root{--accent:#2dd4bf;--accent2:#38bdf8;--bg:#070b12;--card:rgba(255,255,255,.055);--line:rgba(255,255,255,.11);--text:#eef4f8;--muted:#9db0bd}
*{box-sizing:border-box}body{margin:0;font-family:Inter,system-ui,-apple-system,"Segoe UI",sans-serif;color:var(--text);background:radial-gradient(900px 480px at 85% -10%,#2dd4bf33,transparent 60%),radial-gradient(700px 420px at -10% 110%,#38bdf826,transparent 55%),var(--bg);min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:26px 20px 40px}
header{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;min-width:min(100%,320px)}
.logo{width:54px;height:54px;border-radius:16px;background:linear-gradient(135deg,var(--accent),var(--accent2));display:grid;place-items:center;font-weight:900;color:#06121a;font-size:19px;box-shadow:0 10px 30px #2dd4bf55;flex:none}
h1{font-size:clamp(26px,4vw,40px);margin:0;line-height:1.05;letter-spacing:-.02em}
.sub{color:var(--muted);margin:6px 0 0;max-width:640px;line-height:1.45}
.pills{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
.pill{border:1px solid var(--line);background:var(--card);color:var(--muted);border-radius:999px;padding:8px 14px;font-size:13px;backdrop-filter:blur(10px)}
.pill b{color:var(--accent)}
.langs{display:flex;gap:6px;background:var(--card);border:1px solid var(--line);border-radius:999px;padding:5px;backdrop-filter:blur(10px)}
.langs button{border:0;background:transparent;color:var(--muted);font-weight:700;border-radius:999px;padding:7px 13px;cursor:pointer;font-size:13px}
.langs button.on{background:var(--accent);color:#06121a}
.grid{display:grid;gap:16px;margin-top:22px}
.card{background:var(--card);border:1px solid var(--line);border-radius:22px;padding:20px;backdrop-filter:blur(14px);box-shadow:0 18px 44px rgba(0,0,0,.35)}
.card h2{margin:0 0 6px;font-size:17px}.hint{color:var(--muted);font-size:13.5px;line-height:1.5;margin:0}
.big{font-size:clamp(34px,5vw,54px);font-weight:850;letter-spacing:-.03em;line-height:1}
.big small{font-size:15px;color:var(--muted);font-weight:600;letter-spacing:0}
.accent{color:var(--accent)}.muted{color:var(--muted)}
input[type=range]{width:100%;accent-color:var(--accent);height:28px}
label.lab{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap;font-size:13.5px;color:var(--muted);margin-top:14px}
label.lab b{color:var(--text);font-variant-numeric:tabular-nums}
.bar{height:10px;border-radius:99px;background:rgba(255,255,255,.09);overflow:hidden}
.bar i{display:block;height:100%;border-radius:99px;background:linear-gradient(90deg,var(--accent),var(--accent2));transition:width .35s ease}
footer{color:var(--muted);font-size:13px;line-height:1.55;margin-top:20px}
button.act{border:0;border-radius:999px;background:var(--accent);color:#06121a;font-weight:800;padding:11px 18px;cursor:pointer;font-size:14px}
button.ghost{border:1px solid var(--line);border-radius:999px;background:transparent;color:var(--text);font-weight:700;padding:10px 16px;cursor:pointer;font-size:14px}
.lab{grid-template-columns:minmax(280px,5fr) minmax(320px,7fr)}
@media(max-width:820px){.lab{grid-template-columns:1fr}}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:18px}
.mat{margin-top:14px}.mat .row{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap;font-size:14px;margin-bottom:6px}
.mat .row b{font-variant-numeric:tabular-nums}
</style>
</head>
<body>
<div class="wrap">
<header>
  <div class="brand"><div class="logo">1059</div>
    <div><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p></div>
  </div>
  <div class="pills">
    <span class="pill">ARA <b>1059</b> · 127.0.0.1:10590</span>
    <nav class="langs" aria-label="Language">
      <button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button>
    </nav>
  </div>
</header>

<main class="grid lab">
  <section class="card">
    <h2 data-i18n="heroTitle"></h2><p class="hint" data-i18n="heroHint"></p>
    <label class="lab"><span data-i18n="pop"></span><b id="popV"></b></label>
    <input type="range" id="pop" min="10000" max="500000" step="5000" value="120000">
    <label class="lab"><span data-i18n="participation"></span><b id="partV"></b></label>
    <input type="range" id="part" min="0" max="100" step="1" value="62">
    <label class="lab"><span data-i18n="sorting"></span><b id="sortV"></b></label>
    <input type="range" id="sort" min="0" max="100" step="1" value="78">
    <p style="margin:18px 0 0"><button class="ghost" id="reset" data-i18n="reset"></button></p>
  </section>
  <section class="card">
    <div class="kpis">
      <div><div class="hint" data-i18n="recovered"></div><div class="big accent"><span id="rec">–</span> <small data-i18n="perYear"></small></div></div>
      <div><div class="hint" data-i18n="co2"></div><div class="big"><span id="co2">–</span> <small data-i18n="perYear"></small></div></div>
      <div><div class="hint" data-i18n="diversion"></div><div class="big"><span id="div">–</span><small>%</small></div></div>
      <div><div class="hint" data-i18n="landfill"></div><div class="big"><span id="land">–</span> <small data-i18n="perYear"></small></div></div>
    </div>
    <div id="mats" style="margin-top:20px"></div>
    <p class="hint" style="margin-top:14px" data-i18n="estimate"></p>
  </section>
</main>

<footer><span data-i18n="demoNote"></span><br><span data-i18n="footer"></span></footer>
</div>
<script>
const I18N = /*I18N_START*/{"en":{"title":"Recycling Lab","subtitle":"Simulate recycling scenarios: move participation and sorting and see recovered tonnes and avoided CO₂ — a transparent estimate, computed locally.","demoNote":"Demo data is fictional and fixed. Factors are planning estimates, not a measured emissions inventory.","footer":"Local and private: this page talks only to 127.0.0.1:10590 on your machine. No cloud, no telemetry.","heroTitle":"Scenario sliders","heroHint":"Drag and watch the projection update. Waste generation stays at 1.05 kg/person/day in this demo.","pop":"Population","participation":"Household participation","sorting":"Sorting efficiency","recovered":"Recovered","co2":"CO₂e avoided (est.)","diversion":"Diverted from landfill","landfill":"Still to landfill","perYear":"t/year","estimate":"Estimate — fixed per-material factors, no transport or process emissions.","m0":"Paper & cardboard","m1":"Plastic","m2":"Glass","m3":"Metal","m4":"Organics (compost)","reset":"Reset demo"},"pt":{"title":"Laboratório de Reciclagem","subtitle":"Simule cenários de reciclagem: mova adesão e triagem e veja toneladas recuperadas e CO₂ evitado — estimativa transparente, calculada localmente.","demoNote":"Dados da demo são fictícios e fixos. Os fatores são estimativas de planejamento, não um inventário de emissões medido.","footer":"Local e privado: esta página fala só com 127.0.0.1:10590 na sua máquina. Sem nuvem, sem telemetria.","heroTitle":"Controles do cenário","heroHint":"Arraste e veja a projeção atualizar. A geração fica em 1,05 kg/pessoa/dia nesta demo.","pop":"População","participation":"Adesão dos domicílios","sorting":"Eficiência da triagem","recovered":"Recuperado","co2":"CO₂e evitado (est.)","diversion":"Desviado do aterro","landfill":"Ainda para o aterro","perYear":"t/ano","estimate":"Estimativa — fatores fixos por material, sem emissões de transporte ou processo.","m0":"Papel e papelão","m1":"Plástico","m2":"Vidro","m3":"Metal","m4":"Orgânicos (compostagem)","reset":"Restaurar demo"},"es":{"title":"Laboratorio de Reciclaje","subtitle":"Simula escenarios de reciclaje: mueve participación y clasificación y mira toneladas recuperadas y CO₂ evitado — estimación transparente, calculada localmente.","demoNote":"Los datos de la demo son ficticios y fijos. Los factores son estimaciones de planificación, no un inventario de emisiones medido.","footer":"Local y privado: esta página habla solo con 127.0.0.1:10590 en tu máquina. Sin nube, sin telemetría.","heroTitle":"Controles del escenario","heroHint":"Arrastra y mira cómo se actualiza la proyección. La generación queda en 1,05 kg/persona/día en esta demo.","pop":"Población","participation":"Participación de hogares","sorting":"Eficiencia de clasificación","recovered":"Recuperado","co2":"CO₂e evitado (est.)","diversion":"Desviado del vertedero","landfill":"Aún al vertedero","perYear":"t/año","estimate":"Estimación — factores fijos por material, sin emisiones de transporte o proceso.","m0":"Papel y cartón","m1":"Plástico","m2":"Vidrio","m3":"Metal","m4":"Orgánicos (compostaje)","reset":"Restablecer demo"}}/*I18N_END*/;
let LANG = localStorage.getItem("ara1059-lang") || "en";
if (!I18N[LANG]) LANG = "en";
const LOCALES = {en:"en-US", pt:"pt-BR", es:"es-ES"};
function t(k) { return (I18N[LANG] && I18N[LANG][k]) || I18N.en[k] || k; }
function fmt(n, d) { return Number(n).toLocaleString(LOCALES[LANG], {minimumFractionDigits:d||0, maximumFractionDigits:d||0}); }
function applyLang(l) {
  LANG = I18N[l] ? l : "en";
  localStorage.setItem("ara1059-lang", LANG);
  document.documentElement.lang = LANG === "pt" ? "pt-BR" : LANG;
  document.title = t("title") + " — ARA 1059";
  document.querySelectorAll("[data-i18n]").forEach(el => { el.textContent = t(el.dataset.i18n); });
  document.querySelectorAll(".langs button").forEach(b => b.classList.toggle("on", b.dataset.lang === LANG));
  if (window.onLang) window.onLang(LANG);
}
document.querySelectorAll(".langs button").forEach(b => b.addEventListener("click", () => applyLang(b.dataset.lang)));

const MATERIALS = [
  {name:"Paper & cardboard", share:0.22, recovery:0.85, co2_factor:0.9},
  {name:"Plastic", share:0.16, recovery:0.55, co2_factor:1.5},
  {name:"Glass", share:0.08, recovery:0.90, co2_factor:0.3},
  {name:"Metal", share:0.05, recovery:0.92, co2_factor:1.8},
  {name:"Organics (compost)", share:0.45, recovery:0.70, co2_factor:0.5}];
let last = null;
async function run() {
  const pop = +document.getElementById("pop").value;
  const part = +document.getElementById("part").value;
  const sort = +document.getElementById("sort").value;
  document.getElementById("popV").textContent = fmt(pop);
  document.getElementById("partV").textContent = fmt(part) + "%";
  document.getElementById("sortV").textContent = fmt(sort) + "%";
  const body = {population:pop, waste_kg_per_person_day:1.05, participation_pct:part, sorting_pct:sort, materials:MATERIALS};
  const r = await fetch("/api/simulate", {method:"POST", headers:{"Content-Type":"application/json"}, body:JSON.stringify(body)});
  last = await r.json();
  render();
}
function render() {
  if (!last) return;
  document.getElementById("rec").textContent = fmt(last.recovered_t);
  document.getElementById("co2").textContent = fmt(last.co2_avoided_t);
  document.getElementById("div").textContent = fmt(last.diversion_pct, 1);
  document.getElementById("land").textContent = fmt(last.landfill_t);
  const max = Math.max(...last.materials.map(m => m.recovered_t), 1);
  document.getElementById("mats").innerHTML = last.materials.map((m, i) =>
    `<div class="mat"><div class="row"><span>${t("m"+i)}</span><b>${fmt(m.recovered_t)} ${t("perYear")}</b></div>
     <div class="bar"><i style="width:${(m.recovered_t/max*100).toFixed(1)}%"></i></div></div>`).join("");
}
["pop","part","sort"].forEach(id => document.getElementById(id).addEventListener("input", run));
document.getElementById("reset").addEventListener("click", () => {
  document.getElementById("pop").value = 120000;
  document.getElementById("part").value = 62;
  document.getElementById("sort").value = 78;
  run();
});
window.onLang = () => { render(); run(); };
run();

applyLang(LANG);
</script>
</body>
</html>
"####;


fn respond(stream: &mut std::net::TcpStream, status: &str, ctype: &str, body: &str) {
    let head = format!("HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

pub fn handle(method: &str, path: &str, body: &str) -> (String, String, String) {
    match (method, path) {
        ("GET", "/") => ("200 OK".into(), "text/html; charset=utf-8".into(), PAGE.to_string()),
        ("GET", "/api/health") => ("200 OK".into(), "application/json".into(),
            format!("{{\"ok\":true,\"agente\":\"ara1059\",\"porta\":{PORT}}}")),
        ("GET", "/api/demo") => ("200 OK".into(), "application/json".into(), demo_json()),
        ("POST", "/api/simulate") => {
            let parsed = json::parse(body).and_then(|v| Scenario::from_json(&v))
                .and_then(|s| s.simulate());
            match parsed {
                Ok(r) => ("200 OK".into(), "application/json".into(), result_json(&r)),
                Err(e) => ("400 Bad Request".into(), "application/json".into(),
                    format!("{{\"error\":\"{}\"}}", json::escape(&e))),
            }
        }
        _ => ("404 Not Found".into(), "application/json".into(), "{\"error\":\"not found\"}".into()),
    }
}

pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 1059 Recycling Lab at http://127.0.0.1:{PORT} (Ctrl+C to stop)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        let mut header_end = None;
        let mut content_length = 0usize;
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if header_end.is_none() {
                        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                            header_end = Some(pos + 4);
                            let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                            for line in head.lines() {
                                if let Some(v) = line.strip_prefix("content-length:") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                    if let Some(he) = header_end {
                        if buf.len() >= he + content_length { break; }
                    }
                    if buf.len() > 1_000_000 { break; }
                }
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&buf).to_string();
        let mut parts = text.splitn(2, "\r\n\r\n");
        let head = parts.next().unwrap_or("");
        let body = parts.next().unwrap_or("");
        let mut it = head.split_whitespace();
        let method = it.next().unwrap_or("GET");
        let path = it.next().unwrap_or("/").split('?').next().unwrap_or("/");
        let (status, ctype, resp) = handle(method, path, body);
        respond(&mut stream, &status, &ctype, &resp);
    }
    Ok(())
}
