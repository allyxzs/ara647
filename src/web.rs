//! Interface-objeto: agenda telefônica de couro marrom com lombada,
//! argolas, páginas pautadas de papel creme e abas alfabéticas na
//! lateral direita (clicáveis, filtram pela inicial do nome).

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 647 — Sincronizador de Contatos</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#3a2a1a;min-height:100vh;
background:repeating-linear-gradient(45deg,#4a3220 0 14px,#523826 14px 28px,#46301e 28px 42px)}
header{text-align:center;color:#f0dfbc;padding:22px 10px 4px}
h1{margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#d8c49a;margin:4px 0 0;font-style:italic}
.agenda{position:relative;max-width:980px;margin:16px auto 40px;background:#6b4426;
border:3px solid #3c2614;border-radius:14px 22px 22px 14px;padding:18px 58px 18px 34px;
box-shadow:0 18px 40px #000a,inset 0 0 0 3px #8a5f36}
.lombada{position:absolute;left:0;top:0;bottom:0;width:26px;border-radius:14px 0 0 14px;
background:repeating-linear-gradient(0deg,#54341c 0 34px,#6b4426 34px 38px)}
.argolas{position:absolute;left:20px;top:26px;bottom:26px;display:flex;flex-direction:column;
justify-content:space-between}
.argola{width:26px;height:26px;border:4px solid #c9a45c;border-radius:50%;background:transparent;
box-shadow:inset 0 2px 3px #0007}
.pagina{background:repeating-linear-gradient(0deg,#f7eed3 0 30px,#e7d9b4 30px 31px);
border-radius:4px 10px 10px 4px;padding:18px 26px 22px;min-height:560px;
box-shadow:inset 14px 0 18px #b89b5e55}
.abas{position:absolute;right:6px;top:34px;display:flex;flex-direction:column;gap:3px}
.aba{width:46px;padding:5px 0;text-align:center;background:#e9d9ae;color:#5d3b22;
border:2px solid #8a5f36;border-left:none;border-radius:0 8px 8px 0;cursor:pointer;
font:inherit;font-weight:bold;font-size:14px}
.aba.ativa{background:#b5533c;color:#fff8e6}
.aba:hover{background:#f4e7c2}.aba.ativa:hover{background:#b5533c}
.placar{font-style:italic;color:#7a5a34;border-bottom:2px solid #b89b5e;padding-bottom:8px}
.contato{padding:7px 2px;border-bottom:1px dashed #c4ab77}
.contato b{font-size:19px}
.contato .det{color:#6a5136;font-size:14px}
.fonte{display:inline-block;background:#7a4a2b;color:#f7eed3;border-radius:9px;
padding:0 9px;font-size:12px;margin-right:4px}
h2{margin:20px 0 6px;font-size:19px;color:#5d3b22}
.conflito{color:#8f3a26}
.plano{font-size:14px;color:#4a3823}
textarea{width:100%;min-height:150px;font-family:ui-monospace,monospace;font-size:12px;
background:#fffdf2;border:2px solid #b89b5e;border-radius:6px;padding:8px;color:#3a2a1a}
button.acao{background:#5d3b22;color:#f7eed3;border:2px solid #c9a45c;border-radius:8px;
padding:8px 18px;font:inherit;cursor:pointer}
button.acao:hover{background:#7a4a2b}
.nota{font-size:13px;color:#7a5a34;font-style:italic}
</style></head><body>
<header><h1>📒 Sincronizador de Contatos</h1>
<p class="sub">ARA 647 · a agenda de couro que deixa todos os serviços iguais — 127.0.0.1:6470</p></header>
<section class="agenda" aria-label="Agenda telefônica de couro com abas alfabéticas">
<div class="lombada"></div>
<div class="argolas" aria-hidden="true">
<div class="argola"></div><div class="argola"></div><div class="argola"></div>
<div class="argola"></div><div class="argola"></div><div class="argola"></div></div>
<nav class="abas" id="abas" aria-label="Abas alfabéticas"></nav>
<div class="pagina">
<p class="placar" id="placar">abrindo a agenda…</p>
<div id="contatos"></div>
<h2>⚠ Conflitos para conferir</h2>
<div id="conflitos"></div>
<h2>Plano de sincronização</h2>
<div class="plano" id="plano"></div>
<h2>Colar outras fontes</h2>
<p class="nota">Cole seções <code>=== fonte: nome (vcard)</code> ou <code>(csv)</code>.
Tudo é analisado nesta máquina; senhas de serviços nunca são pedidas —
aplicar o plano em cada serviço é passo seu. Campos NOTE do vCard são ignorados.</p>
<textarea id="entrada" aria-label="Fontes de contatos em seções"></textarea>
<p><button class="acao" id="fundir">Fundir na agenda</button></p>
<div id="erro" class="conflito"></div>
</div>
</section>
<script>
let dados=null,letra='todas';
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const inicial=n=>n.normalize('NFD').replace(/[\u0300-\u036f]/g,'').charAt(0).toUpperCase();
function desenhar(){
 const lista=dados.contatos.filter(c=>letra==='todas'||inicial(c.nome)===letra);
 document.getElementById('contatos').innerHTML=lista.map(c=>
  '<div class="contato"><b>'+esc(c.nome)+'</b> '+
  c.fontes.map(f=>'<span class="fonte">'+esc(f)+'</span>').join('')+
  '<div class="det">'+esc(c.telefones.join(' · ')||'sem telefone')+' — '+
  esc(c.emails.join(' · ')||'sem e-mail')+
  (c.organizacoes.length?' · '+esc(c.organizacoes.join(' × ')):'')+'</div></div>').join('')
  ||'<p>Nenhum contato nesta aba.</p>';
}
function mostrar(d){
 dados=d;
 document.getElementById('placar').textContent=d.entradas+' entradas de '+
  d.fontes.join(', ')+' → '+d.total+' contatos ('+d.duplicados_fundidos+' duplicados fundidos)';
 const letras=['todas',...new Set(d.contatos.map(c=>inicial(c.nome)))].sort(
  (a,b)=>a==='todas'?-1:b==='todas'?1:a.localeCompare(b));
 document.getElementById('abas').innerHTML=letras.map(l=>
  '<button class="aba'+(l===letra?' ativa':'')+'" data-l="'+l+'">'+
  (l==='todas'?'✦':l)+'</button>').join('');
 document.querySelectorAll('.aba').forEach(b=>b.onclick=()=>{
  letra=b.dataset.l;
  document.querySelectorAll('.aba').forEach(x=>x.classList.toggle('ativa',x===b));
  desenhar();});
 document.getElementById('conflitos').innerHTML=d.conflitos.length?
  d.conflitos.map(c=>'<p class="conflito">⚠ '+esc(c)+'</p>').join(''):'<p>Nenhum conflito. 🎉</p>';
 document.getElementById('plano').innerHTML=d.plano.map(p=>'<div>· '+esc(p)+'</div>').join('');
 desenhar();
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('fundir').onclick=async()=>{
 const r=await fetch('/api/fundir',{method:'POST',
  body:document.getElementById('entrada').value});
 const d=await r.json();
 document.getElementById('erro').textContent=d.erro?'⚠ '+d.erro:'';
 if(!d.erro){letra='todas';mostrar(d);}
};
</script></body></html>
"##;
