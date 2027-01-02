// The canvas and the controls share one landscape coordinate system.
// Keep the geometry independent of the browser for the input contract tests.
(() => {
  function position(x, y, rect, rotated, scale = 1) {
    return rotated ? {x:(y - rect.top)*scale, y:(rect.right - x)*scale} :
      {x:(x - rect.left)*scale, y:(y - rect.top)*scale};
  }

  // An embedded browser can independently zoom or pan the visual viewport
  // without firing window.resize. Keep touch units in unzoomed CSS pixels.
  function viewport(v, w, h) {
    const scale = v?.scale > 0 ? v.scale : 1;
    const width = Math.round(v?.width > 0 ? v.width * scale : w);
    const height = Math.round(v?.height > 0 ? v.height * scale : h);
    const rotated = height > width;
    return {scale, rotated, width:Math.max(width,height),height:Math.min(width,height),
      x:(v?.offsetLeft || 0) + (rotated ? width / scale : 0), y:v?.offsetTop || 0};
  }

  function movement(x, y, radius) {
    const length = Math.hypot(x, y);
    const scale = radius / Math.max(radius, length);
    const keys = [];
    if (length > radius * .2) {
      if (Math.abs(y) > length * .4) keys.push(y < 0 ? 'KeyW' : 'KeyS');
      if (Math.abs(x) > length * .4) keys.push(x < 0 ? 'KeyA' : 'KeyD');
      if (length >= radius * .94) keys.push('ShiftLeft');
    }
    return {keys, x:x * scale, y:y * scale};
  }

  // A centred horizontal axis, independent of vertical thumb drift. Moving
  // outside the ring saturates steering without losing the captured pointer.
  function raceSteering(dx, travel) {
    const x = Math.max(-1, Math.min(1, dx / Math.max(1, travel)));
    const amount = Math.max(0, (Math.abs(x) - .11) / .89);
    return {x:x * travel, axis:Math.round(1000 * Math.sign(x) * amount * (.58 + .42 * amount)) || 0};
  }

  // Result flags are shared with the Rust ending screens. Negative values
  // identify menus and queries, never a result (even with bit 8 set).
  function resultState(flags) {
    if (flags < 0 || !(flags & 256)) return null;
    return {raid:!!(flags & 64), ready:!(flags & 512)};
  }

  function raidState(flags) {
    return {
      kind: (flags >>> 10) & 15, loaded: (flags >>> 14) & 255, reserve: (flags >>> 22) & 255,
      ads: !!(flags & 128), ended: !!(flags & 256), loading: !!(flags & 512), intro: !!(flags & (1 << 30))
    };
  }
  // Only trim supersampling after sustained missed frames. Keep the game's
  // detail settings and UI, and recover gradually when there is headroom.
  function sampleScale(scale, ms, target) {
    if (ms > Math.max(22, target * 1.4)) return Math.max(.7, scale - .15);
    if (ms < Math.max(17.6, target * 1.04)) return Math.min(1, scale + .05);
    return scale;
  }

  if (typeof document === 'undefined') {
    module.exports = {position, viewport, movement, raceSteering, raidState, resultState, sampleScale};
    return;
  }

  const byId = id => document.getElementById(id);
  const stage = byId('stage'), canvas = byId('glcanvas'), pad = byId('pad');
  const raceStick = byId('race-stick');
  let raceAxis = 0;
  const stick = byId('stick'), more = byId('more'), extras = byId('extras');
  const guide = byId('guide'), portrait = matchMedia('(orientation: portrait)');
  const pointers = new Map(), held = new Set();
  let view;
  let enabled = false, mode = -1, state = null, addLook, clearLook, unlockSound;
  let toastTimer, queued = 0, firing = false;
  const skills = byId('skills'), spells = byId('spells');
  const names = ['专业普攻','突击步枪','战术冲锋枪','战术霰弹枪','重型狙击步枪','加特林机枪','榴弹发射器','火箭筒','火焰喷射器'];
  let soloItem = null, itemChanged = false;
  function jumpLabel(flags) {
    if (pad.classList.contains('swimming')) return '上浮';
    return flags >= 0 && (flags & 7) ? '刹车' : '跳跃';
  }
  function renderRaid(flags) {
    const next = raidState(flags);
    pad.classList.toggle('mounted', !!(flags & 15));
    const scope = byId('scope'), reload = byId('reload'), weapon = byId('weapon');
    scope.setAttribute('aria-pressed', String(next.ads));
    // Dismiss stale feedback after firing or swapping to a different mag.
    if (byId('toast').textContent === '弹匣已满' &&
        (!soloItem?.capacity || next.loaded < soloItem.capacity || next.loading)) {
      clearTimeout(toastTimer);
      byId('toast').textContent = '';
    }
    const blade = next.kind === 9;
    if (flags & 32) byId('jump').textContent = next.intro ? '跳过' : jumpLabel(flags);
    // A blade encodes its catalogue index in the loaded-round field.
    const dagger = blade && next.loaded === 0;
    scope.hidden = dagger;
    scope.textContent = blade ? '重击' : next.ads ? '关镜' : '开镜';
    reload.textContent = next.loading ? '装填中' : '换弹';
    reload.disabled = next.loading || !next.kind || !next.reserve;
    reload.classList.toggle('busy', next.loading);
    const item = next.kind ? soloItem : null;
    weapon.firstElementChild.textContent = item?.name ?? names[next.kind] ?? '近战';
    weapon.lastElementChild.textContent = next.intro ? '准备中' : blade ? '近战' : next.kind ? next.loaded + ' / ' + (item?.reserve ?? next.reserve) : '无限';
    if (next.ended || flags & 15) {
      queued = 0;
      firing = false;
    }
  }

  function notify(text) {
    clearTimeout(toastTimer);
    byId('toast').textContent = text;
    toastTimer = setTimeout(() => { byId('toast').textContent = ''; }, 3000);
  }
  function showExtras(show) {
    spells.hidden = true;
    skills.setAttribute('aria-expanded', 'false');
    extras.hidden = !show;
    more.setAttribute('aria-expanded', String(show));
  }
  function updateFull() {
    for (const button of pad.querySelectorAll('[data-full]')) {
      button.textContent = document.fullscreenElement ? '退出全屏' : '全屏';
    }
  }
  async function fullscreen() {
    showExtras(false);
    try {
      if (document.fullscreenElement) {
        window.screen.orientation?.unlock?.();
        await document.exitFullscreen();
      } else {
        await document.documentElement.requestFullscreen({navigationUI:'hide'});
        await window.screen.orientation.lock('landscape');
      }
    } catch {
      notify(portrait.matches ? '已横置画面，请将手机向左转' : '浏览器限制全屏或方向锁定，已保持横屏布局');
    }
  }
  document.addEventListener('fullscreenchange', updateFull);
  for (const button of pad.querySelectorAll('[data-full]')) button.addEventListener('click', fullscreen);
  skills.addEventListener('click', () => {
    const open = spells.hidden;
    showExtras(false);
    spells.hidden = !open;
    skills.setAttribute('aria-expanded', String(open));
  });
  more.addEventListener('click', () => showExtras(extras.hidden));
  byId('tips').addEventListener('click', () => {
    guide.hidden = false;
    canvas.inert = byId('menu-tools').inert = true;
    const content = guide.firstElementChild;
    content.scrollTop = 0;
    content.focus({preventScroll:true});
  });
  function closeGuide(restore = true) {
    if (guide.hidden) return;
    guide.hidden = true;
    canvas.inert = byId('menu-tools').inert = false;
    if (restore) byId('tips').focus({preventScroll:true});
  }
  byId('dismiss').addEventListener('click', () => closeGuide());
  guide.addEventListener('keydown', e => {
    if (e.key === 'Escape') {
      e.preventDefault();
      closeGuide();
    } else if (e.key === 'Tab') {
      // The scrollable text and close button are the only two focus stops.
      e.preventDefault();
      const content = guide.firstElementChild;
      if (e.target === content) byId('dismiss').focus();
      else {
        content.scrollTop = 0;
        content.focus({preventScroll:true});
      }
    }
  });

  // Multiple pointers can own a key. Releasing one must not cancel another.
  function syncKeys() {
    const next = new Set();
    for (const p of pointers.values()) for (const key of p.keys) next.add(key);
    function send(type, code) {
      canvas.dispatchEvent(new KeyboardEvent(type, {code, bubbles:true, cancelable:true}));
    }
    for (const code of held) if (!next.has(code)) send('keyup', code);
    for (const code of next) if (!held.has(code)) send('keydown', code);
    held.clear();
    for (const code of next) held.add(code);
  }
  function point(e, el = stage) {
    return position(e.clientX, e.clientY, el.getBoundingClientRect(), view.rotated, view.scale);
  }
  function menuPointer(type, p) {
    const x = Math.round(p.x * canvas.width / stage.clientWidth);
    const y = Math.round(p.y * canvas.height / stage.clientHeight);
    wasm_exports.mouse_move(x, y);
    if (type === 'down') wasm_exports.mouse_down(x, y, 0);
    if (type === 'up') wasm_exports.mouse_up(x, y, 0);
  }
  function turn(e) {
    const center = raceStick.offsetWidth / 2;
    const thumb = raceSteering(point(e, raceStick).x - center, center * .61);
    raceAxis = thumb.axis;
    raceStick.firstElementChild.style.transform = 'translateX(' + thumb.x + 'px)';
  }
  function steer(e, p) {
    const at = point(e, stick);
    const center = stick.offsetWidth / 2;
    const move = movement(at.x - center, at.y - center, center * .7);
    p.keys = move.keys;
    stick.firstElementChild.style.transform = 'translate(' + move.x + 'px,' + move.y + 'px)';
    syncKeys();
  }
  function release(id, confirmed = false) {
    const p = pointers.get(id);
    if (!p) return;
    pointers.delete(id);
    if (p.kind === 'fire') firing = false;
    if (p.kind === 'menu') {
      // A touch cancellation must release the button without committing a
      // planning drag at the last sampled map position.
      menuPointer('up', mode === 7 && !confirmed ? {x:-32, y:-32} : p);
    }
    if (p.kind === 'turn') {
      raceAxis = 0;
      raceStick.firstElementChild.style.transform = '';
    }
    if (p.kind === 'stick') stick.firstElementChild.style.transform = '';
    p.el.classList.remove('active');
    syncKeys();
    if (confirmed) p.onRelease?.();
  }
  function cancel() {
    for (const id of pointers.keys()) release(id);
    queued = 0;
    firing = false;
    clearLook?.();
    showExtras(false);
  }
  let scale = 1, since = 0, frames = 0, lastFrame = 0;
  function trackFrame(now, target) {
    if (!enabled || mode !== 1 || document.hidden || target >= 50) return;
    if (!since || now - lastFrame > 350) { since = now; frames = 0; }
    lastFrame = now;
    if (now - since < 1800) { frames++; return; }
    const next = sampleScale(scale, (now - since) / Math.max(1, frames), target);
    since = now;
    frames = 1;
    if (next !== scale) {
      scale = next;
      fitCanvas();
      // Only update the backing buffer. A synthetic viewport resize would
      // cancel the joystick and other fingers currently on the screen.
      window.onresize?.();
    }
  }
  function resizePad() {
    if (!enabled) return;
    const next = viewport(window.visualViewport, innerWidth, innerHeight);
    if (!next.height) return;
    const resize = !view || next.width !== view.width || next.height !== view.height ||
      next.rotated !== view.rotated;
    view = next;
    Object.assign(stage.style, {left:view.x+'px',top:view.y+'px',width:view.width+'px',
      height:view.height+'px',transform:'scale('+(1/view.scale)+') rotate('+(view.rotated?90:0)+'deg)'});
    if (!resize) return;
    cancel();
    since = 0;
    fitCanvas();
    if (mode >= 0) window.onresize?.();
  }
  function fitCanvas() {
    const limit = Math.min(devicePixelRatio, 2, 720 / stage.clientHeight, 1560 / stage.clientWidth);
    const ratio = Math.max(1, limit * (mode === 1 ? scale : 1));
    canvas.style.width = (100 * ratio) + '%';
    canvas.style.height = (100 * ratio) + '%';
    canvas.style.transform = 'scale(' + (1 / ratio) + ')';
  }
  function enable() {
    if (enabled) return;
    enabled = true;
    document.documentElement.classList.add('touch');
    resizePad();
    pad.hidden = mode < 1;
    if (mode > 0) window.dispatchEvent(new Event('resize'));
  }

  function down(e) {
    if (!enabled && e.pointerType === 'touch') enable();
    if (!enabled || mode < 1 || e.button !== 0 || !guide.hidden) return;
    const button = e.target.closest('button');
    const el = button || e.target.closest('#race-stick, #stick, #glcanvas');
    if (!el || button?.disabled || (button && !button.dataset.code && !button.dataset.raid)) return;
    e.preventDefault();
    canvas.focus({preventScroll:true});
    if (el === canvas && pad.classList.contains('ended')) return;
    if (el === canvas && (!extras.hidden || !spells.hidden)) return showExtras(false);
    const kind = el.id === 'fire' ? 'fire' : button ? 'key' : el === raceStick ? 'turn' : el === stick ? 'stick' : mode === 1 ? 'look' : 'menu';
    const same = [...pointers.values()].filter(p => p.el === el);
    const planning = mode === 7 && el === canvas && kind === 'menu';
    if (same.length >= (kind === 'look' || planning ? 2 : 1)) return;
    const p = {...point(e), kind, el, keys:[]};
    pointers.set(e.pointerId, p);
    // The action palette closes on press. Keep capture on a visible parent
    // so a held inspection/lean is released only on lift or cancellation.
    const paletteKey = extras.contains(el) || spells.contains(el);
    (paletteKey ? stage : el).setPointerCapture(e.pointerId);
    if (planning && same.length === 1) {
      // Cancel on empty space, never commit a purchase or a tower move.
      if (same[0].kind === 'menu') menuPointer('up', {x:-32, y:-32});
      same[0].kind = p.kind = 'pinch';
      return;
    }
    if (el.dataset.raid) {
      el.classList.add('active');
      if (kind === 'fire') firing = true;
      if (el.id === 'reload' && !el.disabled) {
        const info = raidState(state);
        // Invasion borrows the equipped armory model, including its magazine.
        if (soloItem?.capacity && info.loaded >= soloItem.capacity) {
          notify('弹匣已满');
          return;
        }
      }
      queued |= Number(el.dataset.raid);
    } else if (kind === 'menu') {
      unlockSound();
      menuPointer('down', p);
    } else if (kind === 'turn') {
      el.classList.add('active');
      turn(e);
    } else if (kind === 'stick') {
      el.classList.add('active');
      steer(e, p);
    } else if (kind === 'key') {
      el.classList.add('active');
      p.keys = [el.dataset.code];
      syncKeys();
      if (paletteKey) showExtras(false);
    }
  }
  function move(e) {
    const p = pointers.get(e.pointerId);
    if (!p) return;
    if (p.kind === 'turn') return turn(e);
    if (p.kind === 'stick') return steer(e, p);
    if (p.kind === 'key') return;
    const at = point(e);
    if (p.kind === 'pinch') {
      const other = [...pointers.values()].find(q => q !== p && q.kind === 'pinch');
      if (other) {
        const span = a => Math.hypot(a.x - other.x, a.y - other.y);
        const change = span(at) - span(p);
        if (Math.abs(change) > .5) wasm_exports.mouse_wheel(0, Math.sign(change) * Math.min(1, Math.abs(change)/12));
      }
      Object.assign(p, at);
      return;
    }
    if (p.kind === 'look' || p.kind === 'fire') {
      const other = p.kind === 'look' && pointers.size > 1 && [...pointers.values()].find(q => q !== p && q.kind === 'look');
      if (other) {
        const distance = a => Math.hypot(a.x - other.x, a.y - other.y);
        const change = distance(at) - distance(p);
        if (Math.abs(change) > .5) wasm_exports.mouse_wheel(0, Math.sign(change));
      } else {
        const gain = Math.min(3, 1600 / stage.clientWidth);
        addLook((at.x - p.x) * gain, (at.y - p.y) * gain);
      }
    }
    Object.assign(p, at);
    if (p.kind === 'menu') menuPointer('move', p);
  }
  // Miniquad's native touch fallback would additionally emit an unrotated click.
  for (const type of ['touchstart','touchmove','touchend','touchcancel']) {
    canvas.addEventListener(type, e => {
      if (!enabled) return;
      e.preventDefault();
      e.stopImmediatePropagation();
    }, {capture:true, passive:false});
  }
  // Chromium can retarget a synthetic click to the button revealed underneath
  // a dismissed palette. Its keyboard actions already ran on pointerdown.
  for (const panel of [extras, spells]) {
    panel.addEventListener('touchstart', e => {
      if (e.target.closest('button[data-code]')) e.preventDefault();
    }, {passive:false});
  }
  stage.addEventListener('pointerdown', down);
  stage.addEventListener('pointermove', move);
  for (const type of ['pointerup','pointercancel','lostpointercapture']) {
    window.addEventListener(type, e => release(e.pointerId, type === 'pointerup'), true);
  }
  for (const type of ['blur','pagehide']) window.addEventListener(type, cancel);
  document.addEventListener('visibilitychange', () => { if (document.hidden) cancel(); });
  window.addEventListener('resize', resizePad);
  window.addEventListener('pageshow', resizePad);
  document.addEventListener('fullscreenchange', resizePad);
  window.visualViewport?.addEventListener('resize', resizePad);
  window.visualViewport?.addEventListener('scroll', resizePad);
  // Prevent WebView double-tap and multi-touch page zoom on game controls.
  // The native name form is a sibling and retains text selection and paste.
  for (const event of ['gesturestart','gesturechange','dblclick']) {
    stage.addEventListener(event, e => { if (enabled) e.preventDefault(); },{passive:false});
  }
  if (matchMedia('(pointer:coarse)').matches) enable();

  window.nanhuTouch = {
    trackFrame,
    // Touch grants transient activation on pointerup. A quick tap can already
    // be over when WASM processes it. Cancellation must discard pending links.
    onMenuRelease(fn) {
      const p = [...pointers.values()].find(p => p.kind === 'menu');
      if (p) p.onRelease = fn;
      else fn();
    },
    get enabled() { return enabled; },
    get rotated() { return !!view?.rotated; },
    connect(add, reset, sound) { addLook = add; clearLook = reset; unlockSound = sound; },
    mode(value) {
      if (value === mode) return;
      mode = value;
      pad.dataset.mode = value;
      byId('panels').querySelector('[data-code="Escape"]').textContent = value === 7 ? '暂停' : '返回';
      pad.hidden = !enabled || mode < 1;
      closeGuide(false);
      // Avoid re-entering Rust input callbacks while it is changing scene.
      since = 0;
      if (enabled) queueMicrotask(() => {
        cancel();
        if (scale !== 1) { fitCanvas(); window.onresize?.(); }
      });
    },
    soloItem(item) { soloItem = item; itemChanged = true; },
    state(flags) {
      // Never release the throttle between lights-out and the running lap.
      // Drop all held pedals before a quiz, finish, or return to walking.
      // Read-only steering query. No key events, camera input or HUD mutations.
      if (flags === -26) return enabled && mode === 1 &&
        (pad.dataset.race === 'grid' || pad.dataset.race === 'run') ? raceAxis : 0;
      if (flags <= -20 && flags >= -28) {
        // -26 is the read-only axis query handled above.
        const phase = ['', 'grid', 'run', 'brief', 'quiz', 'finish', null, 'impact', 'crash'][-20 - flags];
        if (phase !== (pad.dataset.race || '')) {
          const old = pad.dataset.race;
          if (phase) pad.dataset.race = phase;
          else delete pad.dataset.race;
          if (enabled && !(old === 'grid' && phase === 'run')) queueMicrotask(cancel);
        }
        return enabled ? 1 : 0;
      }
      // A separate message preserves the packed raid ammo and menu flags.
      if (flags === -13 || flags === -14) {
        const swim = flags === -13;
        if (swim !== pad.classList.contains('swimming')) {
          pad.classList.toggle('swimming', swim);
          byId('jump').textContent = jumpLabel(state);
          if (!swim) {
            for (const [id,p] of pointers) if (p.el === byId('dive')) release(id);
          }
        }
        return 1;
      }
      if (flags === -16 || flags === -17) {
        const skip = byId('skip-loot'), hidden = flags === -17;
        if (skip.hidden !== hidden) skip.hidden = hidden;
        return 1;
      }
      if (flags === -10 || flags === -11) {
        const available = flags === -10;
        pad.classList.toggle('pickup', available);
        const label = available ? '骑车' : '互动';
        if (byId('action').textContent !== label) byId('action').textContent = label;
        return 1;
      }
      if (!(flags & 64) && flags >= 0 && pad.classList.contains('pickup')) {
        pad.classList.remove('pickup');
        byId('action').textContent = '互动';
      }
      if (!enabled) return 0;
      if (flags === -4) {
        const result = queued | Number(firing);
        queued = 0;
        return result;
      }
      if (flags === -3 || (flags === state && !itemChanged)) return 1;
      itemChanged = false;
      const previous = state;
      state = flags;
      const raid = flags >= 0 && !!(flags & 64);
      const result = resultState(flags);
      const solo = raid && !!(flags & 32);
      const defense = solo && !!(flags & 16);
      if (solo !== pad.classList.contains('solo') || defense !== pad.classList.contains('defense')) {
        showExtras(false);
        pad.classList.toggle('solo', solo);
        pad.classList.toggle('defense', defense);
        skills.textContent = solo ? '装备' : '技能';
        byId('return-round').textContent = solo ? '准备页' : '重选专业';
      }
      if (!!result !== pad.classList.contains('ended')) {
        // Release held movement after leaving the WASM render callback.
        queueMicrotask(cancel);
        pad.classList.toggle('ended', !!result);
      }
      if (result) {
        pad.classList.toggle('raid', raid);
        pad.classList.remove('mounted', 'title');
        const retry = byId('retry-round');
        retry.disabled = !result.ready;
        retry.textContent = !result.ready ? '准备中…' : raid ? '再来一局' : '立即重开';
        return 1;
      }
      if (raid) {
        renderRaid(flags);
        if (previous >= 0 && !(previous & 256) && (previous & 127) === (flags & 127)) return 1;
      } else {
        pad.classList.remove('mounted');
      }
      pad.classList.toggle('raid', raid);
      pad.classList.toggle('title', flags === -1);
      byId('tips').hidden = flags !== -5;
      if (flags !== -5) closeGuide(false);
      pad.classList.toggle('trial', !raid && flags >= 0 && !!(flags & 16));
      if (flags >= 0) {
        // Bit layout matches overlay::campus. Use the current vehicle's own exit key.
        const ride = byId('ride');
        ride.dataset.code = flags & 4 ? 'KeyC' : flags & 2 ? 'KeyX' : 'KeyF';
        ride.textContent = flags & 7 ? '下车' : '骑车';
        if (!solo) byId('jump').textContent = jumpLabel(flags);
        byId('bird').textContent = flags & 8 ? '落地' : '鸟瞰';
        byId('pose').textContent = flags & 1 ? '低速' : '下蹲';
        byId('trial').textContent = flags & 16 ? '结束计时' : '计时';
        for (const code of ['F3','F4']) {
          extras.querySelector('button:not(.raid-only)[data-code="' + code + '"]').hidden = !!(flags & 32);
        }
      }
      return 1;
    }
  };
})();
