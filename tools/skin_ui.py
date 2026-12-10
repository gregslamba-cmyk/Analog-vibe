HTML = """<!doctype html><html><head><meta charset="utf-8"><title>Greg Skin Studio v2</title>
<style>
body{background:#16181d;color:#eceff4;font-family:system-ui,sans-serif;margin:0;padding:14px}
.top{position:sticky;top:0;background:#21252d;padding:10px 14px;border-radius:10px;display:flex;gap:10px;align-items:center;flex-wrap:wrap;z-index:10;box-shadow:0 4px 16px #0009}
button{background:#d99b26;color:#111;border:0;padding:7px 12px;border-radius:6px;font-weight:700;cursor:pointer}
button.tab{background:#2e3440;color:#d8dee9;font-weight:600}
button.tab.act{background:#5e81ac;color:#fff}
button.sec{background:#343a46;color:#eee;font-weight:600;padding:4px 7px;font-size:11px}
button.rst{background:#5c2d36;color:#ffdce0;font-weight:600;padding:4px 7px;font-size:11px}
.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(275px,1fr));gap:12px;margin-top:14px}
.card{background:#222630;border:1px solid #383f4e;border-radius:9px;padding:9px;display:flex;flex-direction:column;gap:7px}
.checker{height:145px;border-radius:7px;display:flex;align-items:center;justify-content:center;background-image:linear-gradient(45deg,#2c303a 25%,transparent 25%),linear-gradient(-45deg,#2c303a 25%,transparent 25%),linear-gradient(45deg,transparent 75%,#2c303a 75%),linear-gradient(-45deg,transparent 75%,#2c303a 75%);background-size:16px 16px;background-position:0 0,0 8px,8px -8px,-8px 0;background-color:#1e2129}
.checker img{max-width:92%;max-height:135px;object-fit:contain}
select,input[type=text]{background:#14161b;color:#f2f4f8;border:1px solid #434a59;border-radius:5px;padding:4px 6px;font-size:12px;width:100%;box-sizing:border-box}
.row{display:flex;gap:5px;flex-wrap:wrap}
small{color:#9aa3b2;font-size:10px;word-break:break-all}
</style></head><body>
<div class="top">
  <strong>Greg Skin Studio v2 (Flood-Fill Esterno)</strong>
  <button class="tab act" onclick="setGrp('cutout',this)">Da Scontornare</button>
  <button class="tab" onclick="setGrp('ready',this)">Già Scontornati</button>
  <button class="tab" onclick="setGrp('panel',this)">Pannelli</button>
  <button onclick="exportAll()">Salva Libreria &amp; manifest.json</button>
  <span id="status" style="color:#8be9fd;font-weight:600"></span>
</div>
<div class="grid" id="grid"></div>
<script>
let DATA = __DATA__;
const TYPES = __TYPES__;
const STYLES = __STYLES__;
let GRP = 'cutout';
function setGrp(g, btn){
  GRP = g;
  document.querySelectorAll('.tab').forEach(b=>b.classList.remove('act'));
  btn.classList.add('act');
  render();
}
function render(){
  const g = document.getElementById('grid'); g.innerHTML = '';
  DATA.forEach((it, i) => {
    if (it.group !== GRP) return;
    const c = document.createElement('div'); c.className = 'card';
    c.innerHTML = `
      <div class="checker"><img id="img_${it.id}" src="/img/${it.id}?t=${Date.now()}"></div>
      <small>${it.src}</small>
      <div class="row">
        <button class="rst" onclick="edit('${it.id}','reset')">Ripristina</button>
        <button class="sec" onclick="edit('${it.id}','cut36')">Scontorna 36</button>
        <button class="sec" onclick="edit('${it.id}','cut58')">Forte 58</button>
        <button class="sec" onclick="edit('${it.id}','circle')">Cerchio 256</button>
        <button class="sec" onclick="edit('${it.id}','trim')">Trim</button>
        <button class="sec" onclick="edit('${it.id}','rot90')">90°</button>
      </div>
      <div class="row">
        <select style="width:48%" onchange="DATA[${i}].type=this.value">${TYPES.map(t=>`<option ${t===it.type?'selected':''}>${t}</option>`).join('')}</select>
        <select style="width:49%" onchange="DATA[${i}].style=this.value">${STYLES.map(s=>`<option ${s===it.style?'selected':''}>${s}</option>`).join('')}</select>
      </div>
      <input type="text" value="${it.name}" onchange="DATA[${i}].name=this.value">
      <label style="font-size:11px"><input type="checkbox" ${it.keep?'checked':''} onchange="DATA[${i}].keep=this.checked"> Includi</label>
    `;
    g.appendChild(c);
  });
}
async function edit(id, op){
  await fetch('/edit?id='+id+'&op='+op);
  document.getElementById('img_'+id).src = '/img/'+id+'?t='+Date.now();
}
async function exportAll(){
  document.getElementById('status').textContent = 'Esportazione in corso...';
  const r = await fetch('/export', {method:'POST', body:JSON.stringify(DATA)});
  const j = await r.json();
  document.getElementById('status').textContent = 'SALVATI ' + j.saved + ' PNG + manifest.json!';
}
render();
</script></body></html>"""
