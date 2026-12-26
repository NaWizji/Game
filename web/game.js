const canvas = document.getElementById('gameCanvas');
const ctx = canvas.getContext('2d');
const hud = document.getElementById('hud');
const hudToggle = document.getElementById('hudToggle');
const muteBtn = document.getElementById('muteBtn');
const donateBtn = document.getElementById('donateBtn');
const langSelect = document.getElementById('langSelect');

// Set canvas size with devicePixelRatio scaling
function resize() {
  const dpr = window.devicePixelRatio || 1;
  canvas.width = canvas.clientWidth * dpr;
  canvas.height = canvas.height * dpr;
  ctx.scale(dpr, dpr);
}
window.addEventListener('resize', resize);
resize();

// Game state
const state = {
  mode: 'TITLE', // TITLE, PLAYING, PAUSED, UPGRADE_SHOP, GAME_OVER
  lastTime: 0,
  deltaTime: 0,
  keys: {},
  audio: {
    masterVolume: 1,
    muted: false,
    sounds: {}
  },
  player: {
    x: 0,
    y: 0,
    vx: 0,
    vy: 0,
    radius: 10,
    speed: 0.5,
    friction: 0.92,
    dashCooldown: 0,
    dashActive: false,
    dashTime: 0,
    dashDuration: 0.2,
    dashInvuln: 0
  },
  camera: { x: 0, y: 0 },
  enemies: [],
  particles: [],
  upgradeCards: [],
  wave: 0,
  maxWaves: 10,
  spawnTimer: 0,
  maxSpawnInterval: 2000,
  gameOverTimer: 0
};

// Input handling
window.addEventListener('keydown', e => {
  state.keys[e.key] = true;
  if (e.key === ' ' || e.key === 'Escape') {
    e.preventDefault();
  }
});
window.addEventListener('keyup', e => {
  state.keys[e.key] = false;
});

// Mouse aim (optional)
let mouseX = 0, mouseY = 0;
canvas.addEventListener('mousemove', e => {
  const rect = canvas.getBoundingClientRect();
  mouseX = e.clientX - rect.left;
  mouseY = e.clientY - rect.top;
});

// Initialize
function init() {
  state.player.x = canvas.width / 2;
  state.player.y = canvas.height / 2;
  state.wave = 0;
  state.spawnTimer = 0;
  state.gameOverTimer = 0;
  state.upgradeCards = [];
  clearInterval(state._spawnInterval);
  state._spawnInterval = setInterval(() => {
    spawnEnemy();
  }, state.maxSpawnInterval);
  updateHUD();
}
init();

// Spawn enemies
function spawnEnemy() {
  const types = ['drifter', 'chaser', 'dasher', 'ranged', 'orbiter'];
  const type = types[Math.floor(Math.random() * types.length)];
  const size = 15 + Math.random() * 10;
  const enemy = {
    x: canvas.width + Math.random() * 200,
    y: canvas.height * Math.random(),
    vx: -2 - Math.random() * 2,
    vy: -Math.random() * 4 - 2,
    type,
    size,
    health: 1,
    speed: 0.5 + Math.random() * 0.5
  };
  state.enemies.push(enemy);
}

// Update game logic
function update(dt) {
  // Clamp delta time
  state.deltaTime = Math.min(dt, 0.05);

  // Player movement
  let dx = 0, dy = 0;
  if (state.keys['w'] || state.keys['W']) dy -= 1;
  if (state.keys['s'] || state.keys['S']) dy += 1;
  if (state.keys['a'] || state.keys['A']) dx -= 1;
  if (state.keys['d'] || state.keys['D']) dx += 1;

  const speed = state.player.speed;
  state.player.vx = dx * speed;
  state.player.vy = dy * speed;

  // Apply friction
  state.player.vx *= state.player.friction;
  state.player.vy *= state.player.friction;

  // Dash (Space)
  if ((state.keys[' '] || state.keys['Shift']) && state.player.dashCooldown <= 0 && !state.player.dashActive) {
    state.player.dashActive = true;
    state.player.dashCooldown = 0.5;
    state.player.dashTime = state.player.dashDuration;
    state.player.dashInvuln = 0.15;
  }

  if (state.player.dashActive) {
    state.player.dashTime -= state.deltaTime;
    state.player.dashInvuln -= state.deltaTime;
    if (state.player.dashTime <= 0) {
      state.player.dashActive = false;
    }
  }

  // Apply velocity
  state.player.x += state.player.vx * state.deltaTime;
  state.player.y += state.player.vy * state.deltaTime;

  // Keep player in bounds with slight wrap
  if (state.player.x < -state.player.radius) state.player.x = canvas.width + state.player.radius;
  if (state.player.x > canvas.width + state.player.radius) state.player.x = -state.player.radius;
  if (state.player.y < -state.player.radius) state.player.y = canvas.height + state.player.radius;
  if (state.player.y > canvas.height + state.player.radius) state.player.y = -state.player.radius;

  // Update dash cooldown
  if (state.player.dashCooldown > 0) state.player.dashCooldown -= state.deltaTime;

  // Update dash invulnerability
  if (state.player.dashInvuln > 0) state.player.dashInvuln -= state.deltaTime;

  // Spawn enemies timer
  state.spawnTimer += state.deltaTime * 1000;
  if (state.spawnTimer > state.maxSpawnInterval) {
    state.spawnTimer = 0;
    spawnEnemy();
  }

  // Update enemies
  for (let i = state.enemies.length - 1; i >= 0; i--) {
    const e = state.enemies[i];
    e.x += e.vx * state.deltaTime;
    e.y += e.vy * state.deltaTime;

    // Simple collision detection (circle vs circle)
    const dist = Math.hypot(e.x - state.player.x, e.y - state.player.y);
    if (dist < state.player.radius + e.size && state.player.dashInvuln <= 0) {
      // Player hit
      state.player.health = (state.player.health || 1) - 1;
      if (state.player.health <= 0) {
        state.mode = 'GAME_OVER';
        clearInterval(state._spawnInterval);
        state.gameOverTimer = 3;
      }
    }
  }

  // Remove off-screen enemies
  state.enemies = state.enemies.filter(e => e.x > -e.size && e.y > -e.size && e.x < canvas.width + e.size && e.y < canvas.height + e.size);
}

// Render
function draw() {
  // Clear
  ctx.clearRect(0, 0, canvas.width, canvas.height);

  // Draw player (glowing circle)
  ctx.beginPath();
  ctx.arc(state.player.x, state.player.y, state.player.radius, 0, Math.PI * 2);
  ctx.fillStyle = '#0ff';
  ctx.shadowColor = '#0ff';
  ctx.shadowBlur = 10;
  ctx.fill();

  // Draw enemies
  state.enemies.forEach(e => {
    ctx.fillStyle = '#ff0';
    ctx.beginPath();
    ctx.arc(e.x, e.y, e.size, 0, Math.PI * 2);
    ctx.fill();
  });

  // Draw particles (simple)
  state.particles.forEach(p => {
    p.y -= state.deltaTime * 50;
    p.x += Math.random() * 2 - 1;
    p.size -= state.deltaTime * 2;
    if (p.size <= 0) {
      state.particles = state.particles.filter(pt => pt !== p);
      return;
    }
    ctx.fillStyle = '#f0f';
    ctx.fillRect(p.x, p.y, p.size, p.size);
  });

  // Draw HUD
  drawHUD();

  // UI messages
  if (state.mode === 'TITLE') {
    ctx.fillStyle = '#0f0';
    ctx.font = '30px "Courier New", monospace';
    ctx.textAlign = 'center';
    ctx.fillText('Synthwave Survival', canvas.width / 2, canvas.height / 2 - 20);
    ctx.fillText('Press SPACE to start', canvas.width / 2, canvas.height / 2);
  } else if (state.mode === 'GAME_OVER') {
    ctx.fillStyle = '#f00';
    ctx.font = '30px "Courier New", monospace';
    ctx.textAlign = 'center';
    ctx.fillText('GAME OVER', canvas.width / 2, canvas.height / 2 - 20);
    ctx.fillText(`Wave: ${state.wave}`, canvas.width / 2, canvas.height / 2 + 10);
  }
}

// HUD update
function drawHUD() {
  hud.style.display = 'flex';
  hudToggle.textContent = state.mode === 'TITLE' ? 'Start' : 'Hide';
  muteBtn.textContent = state.audio.muted ? '🔇' : '🔊';
  donateBtn.textContent = 'Donate';
  const lang = state.audio.lang || 'en';
  langSelect.value = lang;
}

// Game loop
function loop(timestamp) {
  if (!state._startTime) state._startTime = timestamp;
  const dt = timestamp - state._startTime;
  state._startTime = timestamp;

  update(state.deltaTime);
  draw();
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);

// Upgrade system
function showUpgradeShop() {
  state.upgradeCards = [
    { id: 1, name: 'Faster Fire', desc: 'Increase fire rate', effect: () => { state.player.speed *= 1.2; } },
    { id: 2, name: 'Stronger Shots', desc: 'Increase damage', effect: () => { /* add damage logic */ } },
    { id: 3, name: 'Dash Cooldown', desc: 'Reduce dash cooldown', effect: () => { state.player.dashCooldown = Math.max(0, state.player.dashCooldown - 0.1); } }
  ];
}

// Handle upgrade selection
canvas.addEventListener('click', e => {
  if (state.mode !== 'PLAYING' || state.upgradeCards.length === 0) return;
  const rect = canvas.getBoundingClientRect();
  const clickX = e.clientX - rect.left;
  const clickY = e.clientY - rect.top;
  // Simple grid click detection
  const cardWidth = 120;
  const cardHeight = 80;
  const cols = 3;
  const row = Math.floor((clickY - 100) / (cardHeight + 10));
  const col = Math.floor((clickX - 100) / (cardWidth + 10));
  if (row >= 0 && row < 3 && col >= 0 && col < 3) {
    const idx = row * cols + col;
    const card = state.upgradeCards[idx];
    card.effect();
    state.upgradeCards = state.upgradeCards.filter(c => c.id !== card.id);
  }
});

// Start button
hudToggle.addEventListener('click', () => {
  if (state.mode === 'TITLE') {
    state.mode = 'PLAYING';
    init();
  } else if (state.mode === 'PLAYING') {
    state.mode = 'PAUSED';
  } else if (state.mode === 'PAUSED') {
    state.mode = 'PLAYING';
  }
});

// Mute toggle
muteBtn.addEventListener('click', () => {
  state.audio.muted = !state.audio.muted;
});

// Donate button (open link)
donateBtn.addEventListener('click', () => {
  window.open('https://tipply.pl/@hypeclock', '_blank', 'noopener,noreferrer');
});

// Language switch
langSelect.addEventListener('change', e => {
  state.audio.lang = e.target.value;
  updateHUD();
});

// Simplified audio context for Web Audio API (placeholder)
// In a real game you'd connect to actual audio elements.

// Function to update HUD text from i18n (placeholder)
function updateHUD() {
  // This would normally pull translated strings from i18n.js
}

// Start the game from TITLE
