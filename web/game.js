'use strict';
const $ = id => document.getElementById(id);
const canvas = $('c'), ctx = canvas.getContext('2d');
const W = 360, TOP = 64;

const UPGRADES = [
  ['🔥', 'Rastro de fogo', 'Seu caminho queima os inimigos.'],
  ['⚡', 'Raio em cadeia', 'Abates saltam para inimigos próximos.'],
  ['💥', 'Parede explosiva', 'Cada ricochete forte causa uma explosão.'],
  ['⬤', 'Faísca gigante', 'Fica maior e acerta mais fácil.'],
  ['🚀', 'Impulso', 'Lançamentos mais rápidos e longos.'],
  ['⏳', 'Foco profundo', 'Muito mais câmera lenta.'],
  ['❤️', 'Coração', '+1 vida máxima e recupera 2.'],
  ['🛡️', 'Escudo', 'Bloqueia um golpe por onda. Nível 2 explode ao quebrar.'],
  ['🧲', 'Ímã', 'Puxa fragmentos de longe.'],
  ['👥', 'Ecos', 'Cada lançamento cria cópias que atacam.'],
  ['🌀', 'Onda de choque', 'Explode quando você para.'],
  ['🎯', 'Crítico', 'Chance de dano triplo.'],
];
const PERMA = [
  ['life', 'Vida extra', 2, [60, 180]],
  ['focus', 'Mais foco', 3, [30, 70, 140]],
  ['power', 'Mais impulso', 3, [30, 70, 140]],
];
const SKINS = [['Ciano', '#3ef0ff', 0], ['Lima', '#9dff57', 40], ['Ouro', '#ffcf40', 100], ['Rosa', '#ff6ad5', 180], ['Branco', '#ffffff', 300]];

// ---------- dados salvos ----------
const save = Object.assign(
  { shards: 0, best: 0, combo: 0, wave: 0, life: 0, focus: 0, power: 0, skins: [0], skin: 0, sound: true, vib: true, tutorial: false },
  (() => { try { return JSON.parse(localStorage.getItem('ricochete')) || {}; } catch { return {}; } })());
const persist = () => { try { localStorage.setItem('ricochete', JSON.stringify(save)); } catch {} };

// ---------- som ----------
let ac, master;
function audio() {
  if (!ac) {
    const A = window.AudioContext || window.webkitAudioContext;
    if (!A) return;
    ac = new A();
    master = ac.createDynamicsCompressor();
    master.connect(ac.destination);
  }
  if (ac.state === 'suspended') ac.resume();
}
function tone(freq, dur, type, vol, slide, delay = 0) {
  if (!ac || !save.sound) return;
  const t = ac.currentTime + delay, o = ac.createOscillator(), g = ac.createGain();
  o.type = type;
  o.frequency.setValueAtTime(freq, t);
  if (slide) o.frequency.exponentialRampToValueAtTime(Math.max(30, freq * slide), t + dur);
  g.gain.setValueAtTime(vol, t);
  g.gain.exponentialRampToValueAtTime(0.001, t + dur);
  o.connect(g).connect(master);
  o.start(t);
  o.stop(t + dur);
}
const buzz = ms => { if (save.vib && navigator.vibrate) navigator.vibrate(ms); };
const SOUNDS = [
  p => tone(180 + 160 * p, .18, 'triangle', .2, 2.6),
  () => tone(240, .08, 'square', .1, .6),
  c => { const f = 330 * Math.pow(2, Math.min(c - 1, 16) * 2 / 12); tone(f, .14, 'square', .1, 1.5); tone(f * 1.5, .12, 'sine', .12, 0, .04); buzz(12); },
  () => { tone(160, .35, 'sawtooth', .3, .25); buzz(120); },
  p => tone(120 + 200 * p, .05, 'sine', .14, .7),
  () => { tone(900, .09, 'square', .09, .8); buzz(20); },
  () => { tone(440, .1, 'triangle', .15); tone(660, .16, 'triangle', .15, 0, .1); },
  () => { [523, 659, 784].forEach((f, i) => tone(f, .14, 'triangle', .16, 0, i * .06)); },
  () => tone(1400, .07, 'sine', .08, 1.3),
  () => { tone(80, .8, 'sawtooth', .25, 1.8); tone(84, .8, 'sawtooth', .2, 1.8); buzz([60, 60, 60]); },
  () => tone(110, .22, 'sawtooth', .14, .4),
  () => { [392, 330, 262, 196].forEach((f, i) => tone(f, .3, 'triangle', .2, 0, i * .16)); },
  () => { [523, 659, 784, 1047, 784, 1047].forEach((f, i) => tone(f, .22, 'square', .11, 0, i * .11)); },
  () => tone(300, .12, 'sine', .08, .5),
];

// ---------- tela ----------
let scale = 1, H = 640;
function resize() {
  const vw = document.body.clientWidth, cs = getComputedStyle(document.body);
  const vh = window.innerHeight - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom);
  if (mode !== 'playing' && mode !== 'paused' && mode !== 'choose') H = Math.max(520, Math.min(820, W * vh / vw));
  scale = Math.min(vw / W, vh / H);
  const cw = Math.floor(W * scale), ch = Math.floor(H * scale), dpr = Math.min(window.devicePixelRatio || 1, 2);
  $('stage').style.width = cw + 'px';
  $('stage').style.height = ch + 'px';
  canvas.width = cw * dpr;
  canvas.height = ch * dpr;
}
const palette = () => [SKINS[save.skin][1], '#ffffff', '#ff4d6d', '#ff9f1c', '#8f7bff', '#4dffa1', '#ffd257', '#565c8a', '#ff5cf0'];
let colors = palette();
const glowCache = new Map();
function glowSprite(c) {
  let s = glowCache.get(c);
  if (!s) {
    s = document.createElement('canvas');
    s.width = s.height = 64;
    const g = s.getContext('2d'), grad = g.createRadialGradient(32, 32, 0, 32, 32, 32);
    grad.addColorStop(0, c + 'cc');
    grad.addColorStop(.4, c + '44');
    grad.addColorStop(1, c + '00');
    g.fillStyle = grad;
    g.fillRect(0, 0, 64, 64);
    glowCache.set(c, s);
  }
  return s;
}

// ---------- wasm ----------
let wasm, hud = new Float32Array(20);
function exec(d) {
  for (let i = 0; i < d.length; i += 8) {
    const t = d[i], x = d[i + 1], y = d[i + 2], a = d[i + 3], b = d[i + 4], c = d[i + 5];
    const col = colors[d[i + 6]];
    ctx.globalAlpha = Math.max(0, Math.min(1, d[i + 7]));
    if (t === 5) { ctx.drawImage(glowSprite(col), x - a, y - a, a * 2, a * 2); continue; }
    ctx.beginPath();
    if (t === 0) { ctx.fillStyle = col; ctx.arc(x, y, Math.max(0, a), 0, 7); ctx.fill(); }
    else if (t === 1) { ctx.strokeStyle = col; ctx.lineWidth = b; ctx.arc(x, y, Math.max(0, a), 0, 7); ctx.stroke(); }
    else if (t === 2) { ctx.strokeStyle = col; ctx.lineWidth = c; ctx.moveTo(x, y); ctx.lineTo(a, b); ctx.stroke(); }
    else if (t === 3) {
      for (let k = 0; k < b; k++) {
        const an = c + k / b * Math.PI * 2;
        ctx[k ? 'lineTo' : 'moveTo'](x + Math.cos(an) * a, y + Math.sin(an) * a);
      }
      ctx.closePath();
      ctx.fillStyle = col;
      const al = ctx.globalAlpha;
      ctx.globalAlpha = al * .35;
      ctx.fill();
      ctx.globalAlpha = al;
      ctx.strokeStyle = col;
      ctx.lineWidth = 2.5;
      ctx.stroke();
    } else if (t === 4) {
      const txt = b === 0 ? '+' + a : b === 1 ? 'x' + a : 'CRÍTICO!';
      ctx.font = `800 ${b === 1 ? 18 : 13}px system-ui,sans-serif`;
      ctx.textAlign = 'center';
      ctx.fillStyle = col;
      ctx.fillText(txt, x, y);
    }
  }
  ctx.globalAlpha = 1;
}

function background(t) {
  ctx.fillStyle = '#0b0d1a';
  ctx.fillRect(-20, -20, W + 40, H + 40);
  ctx.strokeStyle = '#171b36';
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let x = 0; x <= W; x += 36) { ctx.moveTo(x, TOP); ctx.lineTo(x, H); }
  for (let y = TOP; y <= H; y += 36) { ctx.moveTo(0, y); ctx.lineTo(W, y); }
  ctx.stroke();
  ctx.strokeStyle = '#333a72';
  ctx.lineWidth = 2;
  ctx.strokeRect(1, TOP, W - 2, H - TOP - 1);
}

function label(text, x, y, size, color, align = 'left') {
  ctx.font = `800 ${size}px system-ui,sans-serif`;
  ctx.textAlign = align;
  ctx.fillStyle = color;
  ctx.fillText(text, x, y);
}

function drawHud() {
  const [, wave, lives, max, score, combo, focus, shards, boss, left, , banner] = hud;
  for (let i = 0; i < max; i++) label('♥', 12 + i * 19, 25, 21, i < lives ? '#ff4d6d' : '#343a5e');
  label(score.toLocaleString('pt-BR'), W / 2, 27, 21, '#fff', 'center');
  label(`ONDA ${wave}${wave <= 15 ? '/15' : ''} · ${left} restantes · ◆${shards}`, 12, 47, 11, '#9aa0cc');
  if (combo >= 2) label('COMBO x' + combo, W - 12, 47, 14, '#ffd257', 'right');
  ctx.fillStyle = '#232850';
  ctx.fillRect(12, 55, W - 24, 4);
  ctx.fillStyle = colors[0];
  ctx.fillRect(12, 55, (W - 24) * focus, 4);
  if (boss >= 0) {
    ctx.fillStyle = '#3a1830';
    ctx.fillRect(40, TOP + 8, W - 80, 8);
    ctx.fillStyle = '#ff4d6d';
    ctx.fillRect(40, TOP + 8, (W - 80) * boss, 8);
  }
  if (banner > 0) {
    ctx.globalAlpha = Math.min(1, banner * 2);
    label(wave % 5 === 0 ? 'CHEFE!' : 'ONDA ' + wave, W / 2, H * .4, 40, wave % 5 === 0 ? '#ff4d6d' : '#fff', 'center');
    const intro = { 3: 'Dardos: saia da linha laranja', 4: 'Escudos: use a parede ou pegue por trás', 6: 'Atiradores: corte os tiros em movimento', 7: 'Divisores: viram dois', 5: 'A Colmeia acordou' }[wave];
    if (intro) label(intro, W / 2, H * .4 + 30, 14, '#ffd257', 'center');
    ctx.globalAlpha = 1;
  }
}

// ---------- fluxo ----------
let mode = 'menu', drag = null, earned = 0, tut = -1, tutT = 0;
const screens = ['menu', 'help', 'shop', 'choose', 'paused', 'end'];
function show(id) {
  for (const s of screens) $(s).classList.toggle('hidden', s !== id);
  $('pause').classList.toggle('hidden', mode !== 'playing');
  $('hint').classList.toggle('hidden', mode !== 'playing' || tut < 0);
}
function toMenu() {
  if (mode !== 'menu') bank();
  mode = 'menu';
  drag = null;
  resize();
  $('record').textContent = save.best ? `Recorde ${save.best.toLocaleString('pt-BR')} · onda ${save.wave} · combo x${save.combo}` : '';
  document.querySelectorAll('.gems').forEach(e => e.textContent = save.shards);
  show('menu');
}
function newGame() {
  audio();
  bank();
  mode = 'menu';
  resize();
  wasm.start((Math.random() * 4294967295) >>> 0 || 1, H, save.life, save.focus, save.power);
  earned = 0;
  mode = 'playing';
  drag = null;
  tut = save.tutorial ? -1 : 0;
  tutT = 0;
  setHint();
  wasm.update(0);
  sync();
  show(null);
}
function setHint() {
  $('hint').textContent = ['👆 Arraste para BAIXO e solte para se lançar', '✨ Em movimento você destrói. Parado, cuidado!', '🔗 Cada abate recarrega: encadeie!'][tut] || '';
}
// guarda os fragmentos e recordes da partida (só o que ainda não foi contado)
function bank() {
  if (!wasm || mode === 'menu') return;
  save.shards += hud[7] - earned;
  earned = hud[7];
  save.best = Math.max(save.best, hud[4]);
  save.wave = Math.max(save.wave, hud[1]);
  save.combo = Math.max(save.combo, hud[15]);
  persist();
}
function readHud() {
  hud = new Float32Array(wasm.memory.buffer, wasm.hud_ptr(), 20).slice();
}
function sync() {
  readHud();
  const ev = new Float32Array(wasm.memory.buffer, wasm.events_ptr(), wasm.events_len());
  for (let i = 0; i < ev.length; i += 2) SOUNDS[ev[i]]?.(ev[i + 1]);
  wasm.clear_events();
  const state = hud[0];
  if (mode === 'playing' && state !== 1) {
    bank();
    drag = null;
    if (state === 2) openChoose();
    else openEnd(state === 4);
  }
}
function openChoose() {
  mode = 'choose';
  $('chooseTitle').textContent = `Onda ${hud[1]} vencida!`;
  const box = $('cards');
  box.innerHTML = '';
  for (let i = 0; i < 3; i++) {
    const u = UPGRADES[hud[12 + i]];
    if (!u && i > 0) continue;
    const [icon, name, desc] = u || ['❤️', 'Cura', 'Recupera todas as vidas.'];
    const lv = u ? hud[16 + i] + 1 : 0;
    const b = document.createElement('button');
    b.className = 'card';
    b.style.animationDelay = i * .07 + 's';
    b.innerHTML = `<i>${icon}</i><div><b>${name}${lv > 1 ? `<em>nível ${lv}</em>` : ''}</b><span>${desc}</span></div>`;
    b.onclick = () => {
      audio();
      mode = 'playing';
      wasm.choose(i);
      wasm.update(0);
      sync();
      show(null);
    };
    box.appendChild(b);
  }
  // evita escolher sem querer com o dedo que estava jogando
  box.classList.add('locked');
  setTimeout(() => box.classList.remove('locked'), 450);
  show('choose');
}
function openEnd(won) {
  const record = hud[4] > 0 && hud[4] >= save.best;
  mode = 'end';
  $('endTitle').textContent = won ? '🏆 Você venceu!' : 'Fim de jogo';
  $('endStats').innerHTML = `${record ? '<b style="color:#ffd257">NOVO RECORDE!</b><br>' : ''}Pontos: <b>${hud[4].toLocaleString('pt-BR')}</b><br>Onda: <b>${hud[1]}</b><br>Melhor combo: <b>x${hud[15]}</b><br>Fragmentos: <b>◆ ${hud[7]}</b>`;
  $('endlessBtn').classList.toggle('hidden', !won);
  show(null);
  setTimeout(() => { if (mode === 'end') show('end'); }, won ? 400 : 900);
}
function pause() {
  if (mode !== 'playing') return;
  mode = 'paused';
  drag = null;
  wasm.cancel_aim();
  bank();
  show('paused');
}

// ---------- toque ----------
canvas.addEventListener('pointerdown', e => {
  audio();
  if (mode !== 'playing' || drag) return;
  drag = { id: e.pointerId, x: e.clientX, y: e.clientY };
  try { canvas.setPointerCapture(e.pointerId); } catch {}
});
canvas.addEventListener('pointermove', e => {
  if (!drag || e.pointerId !== drag.id) return;
  wasm.aim((e.clientX - drag.x) / scale, (e.clientY - drag.y) / scale);
});
canvas.addEventListener('pointerup', e => {
  if (!drag || e.pointerId !== drag.id) return;
  const moved = Math.hypot(e.clientX - drag.x, e.clientY - drag.y) / scale;
  wasm.aim((e.clientX - drag.x) / scale, (e.clientY - drag.y) / scale);
  wasm.release();
  drag = null;
  if (tut === 0 && moved > 14) { tut = 1; tutT = 3.5; setHint(); }
});
canvas.addEventListener('pointercancel', () => { drag = null; wasm.cancel_aim(); });
document.addEventListener('contextmenu', e => e.preventDefault());
document.addEventListener('visibilitychange', () => { if (document.hidden) pause(); });
window.addEventListener('keydown', e => { if (e.key === 'Escape') mode === 'paused' ? $('resume').click() : pause(); });
window.addEventListener('resize', () => resize());

// ---------- botões ----------
function toggles() {
  for (const id of ['snd', 'snd2']) $(id).textContent = (save.sound ? '🔊' : '🔇') + ' Som';
  for (const id of ['vib', 'vib2']) $(id).textContent = '📳 ' + (save.vib ? 'Vibrar' : 'Sem vibrar');
}
for (const id of ['snd', 'snd2']) $(id).onclick = () => { audio(); save.sound = !save.sound; persist(); toggles(); };
for (const id of ['vib', 'vib2']) $(id).onclick = () => { save.vib = !save.vib; persist(); toggles(); buzz(30); };
function openShop() {
  document.querySelectorAll('.gems').forEach(e => e.textContent = save.shards);
  $('perma').innerHTML = '';
  for (const [key, name, max, cost] of PERMA) {
    const lv = save[key], b = document.createElement('button');
    b.textContent = `${name} ${'●'.repeat(lv)}${'○'.repeat(max - lv)}  ${lv < max ? '· ' + cost[lv] + ' ◆' : '· máximo'}`;
    b.disabled = lv >= max || save.shards < cost[lv];
    b.onclick = () => { save.shards -= cost[lv]; save[key]++; persist(); audio(); SOUNDS[7](); openShop(); };
    $('perma').appendChild(b);
  }
  $('skins').innerHTML = '';
  SKINS.forEach(([name, color, cost], i) => {
    const own = save.skins.includes(i), b = document.createElement('button');
    b.innerHTML = `<i style="background:${color}"></i>${own ? name : cost + ' ◆'}`;
    b.className = save.skin === i ? 'sel' : '';
    b.disabled = !own && save.shards < cost;
    b.onclick = () => {
      if (!own) { save.shards -= cost; save.skins.push(i); }
      save.skin = i;
      colors = palette();
      persist();
      openShop();
    };
    $('skins').appendChild(b);
  });
  show('shop');
}
$('play').onclick = newGame;
$('again').onclick = newGame;
$('openShop').onclick = openShop;
$('how').onclick = () => show('help');
document.querySelectorAll('.back').forEach(b => b.onclick = toMenu);
$('pause').onclick = pause;
$('resume').onclick = () => { audio(); mode = 'playing'; show(null); };
$('quit').onclick = toMenu;
$('toMenu').onclick = toMenu;
$('endlessBtn').onclick = () => { mode = 'playing'; wasm.endless(); wasm.update(0); sync(); };

// ---------- laço ----------
let last = 0;
const sparks = Array.from({ length: 14 }, () => ({ x: Math.random() * W, y: Math.random() * 640, vx: (Math.random() - .5) * 60, vy: (Math.random() - .5) * 60, c: 2 + (Math.random() * 4 | 0) }));
function frame(now) {
  const dt = Math.min(.05, (now - last) / 1000 || 0);
  last = now;
  step(dt, now / 1000);
  requestAnimationFrame(frame);
}
function step(dt, t) {
  if (mode === 'playing') {
    wasm.update(dt);
    sync();
    if (tut > 0 && mode === 'playing' && (tutT -= dt) <= 0) {
      if (tut === 1) { tut = 2; tutT = 3.5; } else { tut = -1; save.tutorial = true; persist(); $('hint').classList.add('hidden'); }
      setHint();
    }
  } else if (mode === 'end') {
    wasm.update(dt);
  }
  const k = canvas.width / W;
  const shake = mode === 'playing' ? hud[10] : 0;
  ctx.setTransform(k, 0, 0, k, (Math.random() - .5) * shake * k, (Math.random() - .5) * shake * k);
  background(t);
  if (mode === 'menu') {
    for (const s of sparks) {
      s.x += s.vx * dt; s.y += s.vy * dt;
      if (s.x < 0 || s.x > W) s.vx *= -1;
      if (s.y < TOP || s.y > H) s.vy *= -1;
      s.x = Math.max(0, Math.min(W, s.x)); s.y = Math.max(TOP, Math.min(H, s.y));
      ctx.drawImage(glowSprite(colors[s.c]), s.x - 26, s.y - 26, 52, 52);
    }
    return;
  }
  exec(new Float32Array(wasm.memory.buffer, wasm.draw_ptr(), wasm.draw_len()));
  drawHud();
}

(async () => {
  const bytes = await (await fetch('ricochete.wasm')).arrayBuffer();
  wasm = (await WebAssembly.instantiate(bytes, {})).instance.exports;
  toggles();
  toMenu();
  requestAnimationFrame(frame);
  if ('serviceWorker' in navigator && location.protocol === 'https:') navigator.serviceWorker.register('sw.js');
})();
