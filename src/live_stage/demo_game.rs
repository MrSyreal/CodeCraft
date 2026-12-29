pub const HTML5_GAME_DEMO: &str = r#"<!DOCTYPE html>
<html lang="de">
<head>
  <meta charset="utf-8" />
  <title>CodeCraft Live-Stage Mini-Game</title>
  <style>
    body { margin: 0; background: #0f172a; color: #e2e8f0; font-family: sans-serif; display: grid; place-items: center; height: 100vh; }
    canvas { border: 2px solid #38bdf8; border-radius: 8px; background: #020617; }
    p { text-align: center; margin: 8px 0 0; font-size: 14px; color: #94a3b8; }
  </style>
</head>
<body>
  <div>
    <canvas id="game" width="480" height="300"></canvas>
    <p>Steuerung: Pfeiltasten / WASD · Punkte: <strong id="score">0</strong></p>
  </div>
  <script>
    const c = document.getElementById('game'), ctx = c.getContext('2d');
    const keys = {}; let score = 0;
    const p = { x: 220, y: 140, s: 20 }, coin = { x: 100, y: 100, r: 9 };
    addEventListener('keydown', e => keys[e.key] = true);
    addEventListener('keyup', e => keys[e.key] = false);
    function loop() {
      if (keys.ArrowLeft || keys.a) p.x -= 4;
      if (keys.ArrowRight || keys.d) p.x += 4;
      if (keys.ArrowUp || keys.w) p.y -= 4;
      if (keys.ArrowDown || keys.s) p.y += 4;
      p.x = Math.max(0, Math.min(c.width - p.s, p.x));
      p.y = Math.max(0, Math.min(c.height - p.s, p.y));
      if (Math.hypot(p.x + 10 - coin.x, p.y + 10 - coin.y) < 20) {
        score++; document.getElementById('score').textContent = score;
        coin.x = 30 + Math.random() * 420; coin.y = 30 + Math.random() * 240;
      }
      ctx.clearRect(0, 0, c.width, c.height);
      ctx.fillStyle = '#38bdf8'; ctx.fillRect(p.x, p.y, p.s, p.s);
      ctx.fillStyle = '#facc15'; ctx.beginPath(); ctx.arc(coin.x, coin.y, coin.r, 0, Math.PI * 2); ctx.fill();
      requestAnimationFrame(loop);
    }
    loop();
  </script>
</body>
</html>
"#;
