pub const PAGE: &str = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1435 — Spectrum Explorer</title><style>
*{box-sizing:border-box}:root{--accent:#facc15;--accent2:#fb7185}
body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 15% -10%,#facc1533,transparent),radial-gradient(800px 480px at 95% 0%,#fb71852b,transparent),#070b16;color:#eef2ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:16px;align-items:center;justify-content:space-between}
h1{font-size:clamp(28px,5vw,52px);margin:4px 0}h1 b{color:var(--accent)}.sub{color:#c7d2fe;font-size:18px;margin:0}
.langs{display:flex;gap:8px;flex-wrap:wrap}.langs button,.pill{border:1px solid #ffffff33;background:#ffffff14;color:#fff;border-radius:999px;padding:9px 16px;font-weight:800;cursor:pointer}
.langs button.on{background:var(--accent);color:#111827}.pill{display:inline-block;color:var(--accent);cursor:default}
main{display:flex;flex-direction:column;gap:20px}.grid2{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:20px}@media(max-width:820px){main{grid-template-columns:1fr}}
.card{background:linear-gradient(160deg,#ffffff1c,#ffffff08);border:1px solid #ffffff2b;border-radius:28px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px #0008;margin-top:20px}
.ruler{position:relative;display:flex;overflow:hidden;border-radius:18px;margin:26px;height:120px;background:linear-gradient(90deg,#7c2d12,#b45309,#facc15,#22c55e,#38bdf8,#818cf8,#e879f9)}.ruler span{flex:1;display:flex;align-items:flex-end;justify-content:center;padding:10px 2px;font-size:12px;font-weight:800;color:#111827;background:#0002;border-right:1px solid #fff8}.marker{position:absolute;top:0;bottom:0;left:52%;width:5px;background:#fff;box-shadow:0 0 18px #fff;animation:slide 5s ease-in-out infinite alternate}@keyframes slide{to{left:88%}}
form{display:flex;flex-direction:column;gap:14px}label{display:flex;flex-direction:column;gap:6px;font-weight:700;color:#dbeafe}
input{padding:13px 15px;border-radius:14px;border:1px solid #ffffff33;background:#0b1224;color:#fff;font-size:17px;width:100%}
form button{padding:14px;border:0;border-radius:999px;background:linear-gradient(90deg,var(--accent),var(--accent2));font-weight:900;font-size:16px;cursor:pointer;color:#111827}
form button.ghost{background:#ffffff18;color:#fff;border:1px solid #ffffff33}
.cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:12px;margin:14px 0}
.stat{background:#ffffff12;border:1px solid #ffffff24;border-radius:20px;padding:14px;overflow-wrap:anywhere}.stat small{color:var(--accent);font-weight:800;text-transform:uppercase}.stat strong{display:block;font-size:clamp(20px,3vw,30px);margin-top:4px}
pre{white-space:pre-wrap;overflow-wrap:anywhere;background:#050914;border:1px solid #ffffff22;border-radius:18px;padding:16px;max-height:420px;overflow:auto}
.hint{color:#a5b4fc}footer{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;color:#94a3b8;padding:20px 4px}
</style></head><body><div class="wrap">
<header><div><span class="pill">ARA 1435 · Rust · 127.0.0.1:14350</span><h1>ARA <b>1435</b> — Spectrum Explorer</h1><p class="sub" data-i18n="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><section class="card hero"><p class="pill" data-i18n="hero"></p><div class="ruler" aria-hidden="true"><span>radio</span><span>micro</span><span>IR</span><span>visible</span><span>UV</span><span>X</span><span>gamma</span><b class="marker"></b></div><p class="hint" data-i18n="hint"></p></section><div class="grid2"><section class="card"><form id="form"><label><span data-i18n="wavelength"></span><input id="f-wavelength" type="text" inputmode="decimal" value="5e-7"></label><label><span data-i18n="frequency"></span><input id="f-frequency" type="text" inputmode="decimal" value="0"></label><button type="submit" data-i18n="run"></button><button type="button" id="demoBtn" class="ghost" data-i18n="demo"></button></form><p class="hint" data-i18n="limits"></p></section><section class="card"><h2 data-i18n="results"></h2><div id="cards" class="cards"></div><pre id="out"></pre></section></div></main>
<section class="card"><h2 data-i18n="demoTitle"></h2><div id="demoCards" class="cards"></div></section>
<footer><span data-i18n="privacy"></span><span data-i18n="limits"></span></footer></div>
<script>
const I18N={"en": {"subtitle": "Electromagnetic spectrum and telescope types explorer", "hero": "Spectrum ruler · radio → gamma", "wavelength": "Wavelength (m)", "frequency": "or frequency (Hz, 0 = ignore)", "run": "Explore", "demo": "Load demo", "results": "Exploration result", "demoTitle": "Deterministic demo sweep", "privacy": "Local only · 127.0.0.1 · no telemetry", "limits": "Band boundaries are conventions.", "hint": "Try 5e-7 m (green light) or 0.21 m (radio)."}, "pt": {"subtitle": "Explorador do espectro eletromagnético e tipos de telescópio", "hero": "Régua do espectro · rádio → gama", "wavelength": "Comprimento de onda (m)", "frequency": "ou frequência (Hz, 0 = ignorar)", "run": "Explorar", "demo": "Carregar demo", "results": "Resultado da exploração", "demoTitle": "Varredura demo determinística", "privacy": "Só local · 127.0.0.1 · sem telemetria", "limits": "Limites de banda são convenções.", "hint": "Tente 5e-7 m (luz verde) ou 0,21 m (rádio)."}, "es": {"subtitle": "Explorador del espectro electromagnético y tipos de telescopio", "hero": "Regla del espectro · radio → gamma", "wavelength": "Longitud de onda (m)", "frequency": "o frecuencia (Hz, 0 = ignorar)", "run": "Explorar", "demo": "Cargar demo", "results": "Resultado de la exploración", "demoTitle": "Barrido demo determinístico", "privacy": "Solo local · 127.0.0.1 · sin telemetría", "limits": "Los límites de banda son convenciones.", "hint": "Prueba 5e-7 m (luz verde) o 0,21 m (radio)."}};
let lang=localStorage.getItem('ara1435-lang')||'en'; if(!I18N[lang])lang='en';
function apply(l){lang=l;localStorage.setItem('ara1435-lang',l);document.documentElement.lang=l==='pt'?'pt-BR':l;
 document.querySelectorAll('[data-i18n]').forEach(e=>e.textContent=I18N[l][e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll('[data-lang]').forEach(b=>b.classList.toggle('on',b.dataset.lang===l));}
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>apply(b.dataset.lang));
function cards(el,obj){el.innerHTML='';Object.entries(obj||{}).slice(0,8).forEach(([k,v])=>{if(typeof v==='object')return;
 const d=document.createElement('div');d.className='stat';d.innerHTML='<small></small><strong></strong>';
 d.querySelector('small').textContent=k.replaceAll('_',' ');d.querySelector('strong').textContent=typeof v==='number'?Number(v.toPrecision(6)).toString():v;el.appendChild(d);});}
async function demo(){const r=await fetch('/api/demo');const j=await r.json();cards(document.getElementById('demoCards'),j.summary||j);
 document.getElementById('out').textContent=JSON.stringify(j,null,2);cards(document.getElementById('cards'),j.summary||j);}
document.getElementById('demoBtn').onclick=demo;
document.getElementById('form').onsubmit=async e=>{e.preventDefault();const v={};
 document.querySelectorAll('input').forEach(i=>v[i.id.slice(2)]=i.value);
 const payload=(()=>{return +v.frequency>0?{frequency_hz:+v.frequency}:{wavelength_m:+v.wavelength};})();
 const r=await fetch('/api/explore',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(payload)});
 const j=await r.json();document.getElementById('out').textContent=JSON.stringify(j,null,2);
 cards(document.getElementById('cards'),j.summary||j);};
apply(lang);demo();
</script></body></html>"#;
