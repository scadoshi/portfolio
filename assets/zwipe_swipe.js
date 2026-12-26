// Zwipe's swipe, as the app runs it. Everything under "Zwipe's own code" is cut from the app
// (330c820f, components/src/card_motion.rs and dynamic_swipe.rs) and a test holds it there word for
// word. The lines that start with `ran(` are this page's: each says that a line of the app's has run
// and hands out what it has just worked out, and leaves it as it was.
//
// `zwipeSwipe()` gives a hand that drags one card. Points are in the window's pixels, times in
// milliseconds. `would` and `release` give JSON: the lines that ran, in order, with their values,
// what the app was told and the frames of the flight.
window.zwipeSwipe = () => {
  // The app's page, as far as its code asks: a card at rest in `room`, and a stack that keeps what
  // it is told. This page draws the cards itself.
  let room = { left: 0, top: 0, width: 1, height: 1 }, innerWidth = 1, innerHeight = 1;
  let lines = [], values = {}, told = null, flown = null;
  const ran = (line, value = null) => { lines.push(line); values[line] = value; };
  const M = {}, on = {}, document = { timeline: { currentTime: 0 } };
  const addEventListener = (type, heard) => { on[type] = heard; };
  const requestAnimationFrame = () => 0;
  const root = { dataset: { allowed: 'left right up down' }, classList: { remove() {} } };
  let at = [0, 0];
  const card = {
    dataset: {}, style: {}, parentElement: root, setPointerCapture() {}, querySelector: () => null,
    get offsetWidth() { return room.width; },
    get offsetHeight() { return room.height; },
    getBoundingClientRect: () => ({ left: room.left + at[0], top: room.top + at[1], width: room.width, height: room.height }),
  };
  const topOf = (target) => target;
  const still = () => false;
  const unhover = () => {}, draw = () => {}, place = () => {}, spring = () => {};
  const tell = (_, report) => { if (report[0] !== 2) told = report; };
  const play = (_, frames) => { flown = frames.map((f) => [...f.translate.split(' '), f.rotate].map(parseFloat)); };
  let flight = null;

  // Zwipe's own code.

  const FLICK = 800, FLICK_PX = 36, WINDOW = 80, STRAIGHT = 0.85, GRAVITY = 3000;

  M.note = (d, e) => {
    d.trail.push([e.timeStamp, e.clientX, e.clientY]);
    while (d.trail.length > 2 && e.timeStamp - d.trail[0][0] > WINDOW * 2) d.trail.shift();
  };

  M.flickOf = (d, e) => {
    const tr = d.trail, [, lx, ly] = tr[tr.length - 1];
    if (e.clientX !== lx || e.clientY !== ly) M.note(d, e);
    const [t1, x1, y1] = tr[tr.length - 1];
    if (e.timeStamp - t1 > WINDOW / 2) return null;
    let i = tr.length - 1;
    while (i > 0 && t1 - tr[i][0] < WINDOW) i--;
    const s = tr.slice(i), [t0, x0, y0] = s[0], dt = (t1 - t0) / 1000;
    if (dt < 0.012) return null;
    const dx = x1 - x0, dy = y1 - y0, dist = Math.hypot(dx, dy);
    let path = 0;
    for (let i = 1; i < s.length; i++) path += Math.hypot(s[i][1] - s[i - 1][1], s[i][2] - s[i - 1][2]);
    const speed = dist / dt;
    ran('speed', speed);
    if (speed < FLICK || dist < FLICK_PX || dist < STRAIGHT * path) return null;
    return { vx: dx / dt, vy: dy / dt, speed };
  };

  M.throwPath = (box, from, f, T) => {
    const { cx, cy, half } = box, ux = f.vx / f.speed, uy = f.vy / f.speed;
    const out = (at, u, size) => (u > 0 ? (size + half - at) / u : u < 0 ? (-half - at) / u : Infinity);
    const across = out(cx + from.x, ux, innerWidth) <= out(cy + from.y, uy, innerHeight);
    const past = ([x, y]) => (across ? (ux > 0 ? cx + x > innerWidth + half : cx + x < -half) : uy > 0 ? cy + y > innerHeight + half : cy + y < -half);
    const at = (push, s) => [from.x + f.vx * s + push * ux * s * s / 2, from.y + f.vy * s + (GRAVITY + push * uy) * s * s / 2];
    let push = 0;
    for (let i = 0; i < 16 && !past(at(push, T)); i++) push = push * 1.5 + 1000;
    return (s) => at(push, s);
  };

  // A drag turns the card TURN_PER_WIDTH degrees for each card width it goes, one way when it was
  // grabbed above its middle and the other below. A slow release past COMMIT_PX throws it at
  // THROW px/s. Its flight lasts FLY_MS, drawn from STEPS points on its path. A touch that
  // starts within EDGE px of the left edge is the system's back swipe, never a drag.
  const TURN_PER_WIDTH = 24, COMMIT_PX = 90, SECTOR = 35, THROW = 1400, FLY_MS = 420, TAP = 10, STEPS = 24, EDGE = 24;

  const DIRS = ['left', 'right', 'up', 'down'];

  // The direction a release points, or null in the dead zone between two.
  const sector = (x, y) => {
    ran('asked');
    const a = (Math.atan2(-y, x) * 180) / Math.PI;
    ran('angle', a);
    const near = (c) => Math.abs(((a - c + 540) % 360) - 180) <= SECTOR;
    ran('near');
    ran('nearest');
    return near(0) ? 'right' : near(90) ? 'up' : near(180) ? 'left' : near(-90) ? 'down' : null;
  };

  let drag = null, raf = 0, edge = false;

  const lean = (d, x, y) => {
    const across = Math.abs(x) >= Math.abs(y), along = across ? Math.abs(x) : Math.abs(y);
    const share = Math.min(20, Math.floor((along / COMMIT_PX) * 20)) / 20;
    const dir = !share ? 4 : across ? (x >= 0 ? 1 : 0) : y < 0 ? 2 : 3;
    if (dir === d.lean[0] && share === d.lean[1]) return;
    d.lean = [dir, share];
    tell(d.root, [2, dir, share, 0, 0, 0, 0, 0]);
  };

  addEventListener('pointerdown', (e) => {
    const el = topOf(e.target);
    if (!el || e.button !== 0 || still() || drag || e.clientX < EDGE) return;
    e.stopPropagation();
    el.setPointerCapture(e.pointerId);
    const r = el.getBoundingClientRect(), root = el.parentElement;
    root.classList.remove('dyn-spring');
    el.dataset.held = '';
    const turn = (TURN_PER_WIDTH / Math.max(1, el.offsetWidth)) * (e.clientY < r.top + r.height / 2 ? 1 : -1);
    drag = { el, root, id: e.pointerId, px: e.clientX, py: e.clientY, x: 0, y: 0, rot: 0, turn, touch: e.pointerType === 'touch', lean: [4, 0], trail: [[e.timeStamp, e.clientX, e.clientY]] };
    unhover();
    // The hover tilt misses this press, so its lean comes off here.
    const face = el.querySelector('.flip-face');
    if (face) face.style.rotate = '';
  }, true);

  addEventListener('pointermove', (e) => {
    if (!drag || e.pointerId !== drag.id) return;
    e.stopPropagation();
    drag.x = e.clientX - drag.px; drag.y = e.clientY - drag.py; drag.rot = drag.x * drag.turn;
    M.note(drag, e);
    lean(drag, drag.x, drag.y);
    if (!raf) raf = requestAnimationFrame(draw);
  }, true);

  const release = (e) => {
    if (!drag || e.pointerId !== drag.id) return;
    e.stopPropagation();
    const d = drag, up = e.type === 'pointerup';
    drag = null;
    lean(d, 0, 0);
    // A cancelled press was never let go: the card springs back and nothing is thrown or tapped.
    if (!up) { spring(d.root); return; }
    d.x = e.clientX - d.px; d.y = e.clientY - d.py; d.rot = d.x * d.turn;
    ran('moved', [d.x, d.y]);
    const dist = Math.hypot(d.x, d.y);
    ran('dist', dist);
    if (up && dist < TAP) { delete d.el.dataset.held; place(d.root, 0, 0, 0); tell(d.root, [1, d.touch ? 1 : 0, d.px, d.py, e.clientX, e.clientY, 0, 0]); return; }
    const f = up ? M.flickOf(d, e) : null;
    ran('flick', f && f.speed);
    const v = f ? [f.vx, f.vy] : dist >= COMMIT_PX ? [d.x, d.y] : null;
    ran('aim', v);
    const dir = v && sector(v[0], v[1]);
    ran('way', dir);
    ran('unread');
    if (!dir || !(d.root.dataset.allowed || '').split(' ').includes(dir)) { spring(d.root); return; }
    ran('undo');
    if (dir === 'down') { spring(d.root); tell(d.root, [0, 3, 0, 0, 0, 0, 0, 0]); return; }
    const vx = f ? f.vx : (d.x / dist) * THROW, vy = f ? f.vy : (d.y / dist) * THROW;
    // The thrown card flies at once, from where it was let go, still the top layer
    // (`data-flung`); the stack's exiting card takes the flight over at the same moment of it.
    // The next card comes up at rest.
    d.el.dataset.flung = '';
    d.el.style.translate = d.x.toFixed(1) + 'px ' + d.y.toFixed(1) + 'px';
    d.el.style.rotate = d.rot.toFixed(2) + 'deg';
    if (!still()) {
      const frames = path(d.el, d.x, d.y, d.rot, vx, vy, d.turn), start = document.timeline.currentTime;
      ran('path', frames.length);
      flight = { frames, start, anim: play(d.el, frames, start) };
    }
    place(d.root, 0, 0, 0);
    tell(d.root, [0, DIRS.indexOf(dir), d.x, d.y, d.rot, vx, vy, d.turn]);
    ran('told', dir);
  };
  addEventListener('pointerup', release, true);
  addEventListener('pointercancel', release, true);

  // The keyframes of a flight for `el`, standing x, y off its rest and turned rot, thrown at vx, vy.
  const path = (el, x, y, rot, vx, vy, turn) => {
    const r = el.getBoundingClientRect(), speed = Math.hypot(vx, vy);
    const box = { cx: r.left + r.width / 2 - x, cy: r.top + r.height / 2 - y, half: Math.hypot(el.offsetWidth, el.offsetHeight) / 2 + 8 };
    const T = FLY_MS / 1000, at = M.throwPath(box, { x, y }, { vx, vy, speed }, T), frames = [];
    for (let i = 0; i <= STEPS; i++) {
      const [px, py] = at((T * i) / STEPS);
      frames.push({ translate: px.toFixed(1) + 'px ' + py.toFixed(1) + 'px', rotate: (rot + (px - x) * turn).toFixed(2) + 'deg' });
    }
    return frames;
  };

  // This page's side again.

  const event = (type, x, y, ms) => ({
    type, target: card, button: 0, pointerId: 1, pointerType: 'mouse', clientX: x, clientY: y, timeStamp: ms, stopPropagation() {},
  });
  const end = (type, x, y, ms) => {
    lines = []; values = {}; told = null; flown = null;
    const lean = drag ? drag.lean : [4, 0];
    if (drag) at = [x - drag.px, y - drag.py];
    on[type](event(type, x, y, ms));
    return JSON.stringify({ lines, values, told, flown, lean });
  };
  return {
    // Takes the card. Gives the degrees it turns for each pixel across, or nothing if the app
    // would not take it.
    press: (x, y, ms, left, top, width, height, windowWidth, windowHeight) => {
      room = { left, top, width, height }; innerWidth = windowWidth; innerHeight = windowHeight; at = [0, 0];
      on.pointerdown(event('pointerdown', x, y, ms));
      return drag ? drag.turn : undefined;
    },
    move: (x, y, ms) => { on.pointermove(event('pointermove', x, y, ms)); },
    // What letting go here would come to: the app's release, on a copy of the drag.
    would: (x, y, ms) => {
      const held = drag;
      if (held) drag = { ...held, trail: [...held.trail] };
      const answer = end('pointerup', x, y, ms);
      drag = held;
      return answer;
    },
    release: (x, y, ms) => end('pointerup', x, y, ms),
  };
};
