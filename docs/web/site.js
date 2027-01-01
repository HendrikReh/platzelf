// The pitch uses the game's 122 × 80 m Blender projection. Each frame in the
// replay contains one second of simulated player and ball positions in dm.
async function replay() {
  const response = await fetch('web/replay.json');
  if (!response.ok) return;
  const {frames, start, shirts, clubs, score: goals} = await response.json();
  const pitch = document.querySelector('.stadium');
  const canvas = pitch.querySelector('canvas');
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  const toggle = document.querySelector('#toggle');
  const score = document.querySelector('.score');
  const clock = score.querySelector('time');
  ['.home', '.away'].forEach((side, s) => { score.querySelector(side).textContent = clubs[s]; });
  score.querySelector('b').textContent = goals.join(' – ');
  const reduce = matchMedia('(prefers-reduced-motion: reduce)');
  const colours = ['#c0f462', '#71bfff'];
  let wanted = !reduce.matches;
  let visible = true;
  let handle = 0;
  let previous = 0;
  let elapsed = 0;
  const circle = (x, y, radius, fill) => {
    ctx.fillStyle = fill;
    ctx.beginPath();
    ctx.arc(x, y, radius, 0, 2 * Math.PI);
    ctx.fill();
  };
  function draw() {
    const k = Math.floor(elapsed);
    const [owner, ball, players] = frames[k];
    const [, nextBall, nextPlayers] = frames[k + 1];
    const mix = (a, b) => a + (b - a) * (elapsed - k);
    const x = (a, b) => (85 + mix(a[0], b[0])) * 1.5;
    const y = (a, b) => (60 + mix(a[1], b[1])) * 1.5;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.font = 'bold 19px Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    players.forEach((side, s) => side.forEach((p, i) => {
      const q = nextPlayers[s][i];
      const px = x(p, q), py = y(p, q);
      circle(px, py + 4, 22, '#0006');
      circle(px, py, 22, '#09141c');
      circle(px, py, 19, i ? colours[s] : ['#ffb65b', '#ff99be'][s]);
      ctx.fillStyle = '#09141c';
      ctx.fillText(shirts[s][i], px, py + 1);
    }));
    const bx = x(ball, nextBall) + (owner ? -24 : 24), by = y(ball, nextBall) - 11;
    circle(bx, by, 11, '#081119');
    circle(bx, by, 9, 'white');
    circle(bx, by, 3.8, '#081119');
    const t = start + k;
    const value = Math.floor(t / 60) + ':' + String(t % 60).padStart(2, '0');
    if (clock.textContent !== value) clock.textContent = value;
  }
  function frame(now) {
    if (previous) elapsed = (elapsed + Math.min(now - previous, 100) / 500) % (frames.length - 1);
    previous = now;
    draw();
    handle = requestAnimationFrame(frame);
  }
  function sync() {
    cancelAnimationFrame(handle);
    previous = 0;
    toggle.textContent = wanted ? 'Pause replay' : 'Play replay';
    toggle.classList.toggle('playing', wanted);
    if (wanted && visible && !document.hidden) handle = requestAnimationFrame(frame);
  }
  draw();
  score.hidden = toggle.hidden = false;
  toggle.addEventListener('click', () => { wanted = !wanted; sync(); });
  reduce.addEventListener('change', () => { wanted = !reduce.matches; sync(); });
  document.addEventListener('visibilitychange', sync);
  new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; sync(); }).observe(pitch);
  sync();
}
if (document.querySelector('.stadium')) replay().catch(() => { /* Keep the stadium still. */ });

for (const block of document.querySelectorAll('.code')) {
  const button = document.createElement('button');
  button.type = 'button';
  button.textContent = 'Copy';
  button.setAttribute('aria-live', 'polite');
  const code = block.querySelector('code');
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = 'Copied';
    } catch {
      const range = document.createRange();
      range.selectNodeContents(code);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = 'Selected';
    }
    setTimeout(() => { button.textContent = 'Copy'; }, 1800);
  });
  block.append(button);
}

const viewer = document.querySelector('dialog');
if (viewer?.showModal) {
  const image = viewer.querySelector('img');
  function close() { viewer.close(); }
  for (const link of document.querySelectorAll('.shot')) {
    link.addEventListener('click', event => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      image.alt = link.querySelector('img').alt;
      image.src = viewer.querySelector('a').href = link.href;
      viewer.showModal();
    });
  }
  viewer.querySelector('button').addEventListener('click', close);
  viewer.addEventListener('click', event => { if (event.target === viewer) close(); });
}
