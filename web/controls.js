(() => {
  const screen = document.getElementById('glcanvas');
  const message = document.getElementById('message');
  const music = document.getElementById('song');
  const touch = window.nanhuTouch;
  const delivery = window.nanhuDelivery;
  let starting = false, blocked = false, silent = false;
  music.volume = 0;
  // Give the canvas an accessible description of actual media playback.
  for (const [event, state] of [['playing','播放中'], ['pause','已暂停'], ['error','音频不可用']]) {
    music.addEventListener(event, () => screen.setAttribute('aria-label', '武理人生-南湖游戏，卓越之歌' + state));
  }
  function playSong(gesture = false) {
    if (gesture) blocked = false;
    if (!music.src || !active() || !music.paused || starting || blocked || music.error) return;
    starting = true;
    try {
      Promise.resolve(music.play()).catch(e => {
        if (e.name !== 'AbortError') blocked = true;
      }).finally(() => { starting = false; });
    } catch {
      blocked = true;
      starting = false;
    }
  }
  function pauseSong() {
    if (music.volume !== 0) music.volume = 0;
    if (!music.paused) music.pause();
  }
  let mode = -1, eventActive = false, showingResult = false, drag = false, last = null, pending = false, serial = 0;
  let dx = 0, dy = 0, dragHeld = false, preferDrag = false, resumeLock = false;
  let retryAfterRespawn = false;
  let effects, motor, wind, vocal;
  function stopVocal() {
    if (!vocal) return;
    vocal.source.stop();
    vocal.level.disconnect();
    vocal = null;
  }
  function stopWind() {
    wind?.source.stop();
    wind = undefined;
  }
  function stopMotor() {
    motor?.source.stop();
    motor = undefined;
  }
  const locked = () => document.pointerLockElement === screen;
  let graphicsLost = false;
  const active = () => !graphicsLost && document.hasFocus() && !document.hidden;
  // Measure completed game callbacks, excluding RAF ticks skipped by the cap.
  // Update only the small readout twice a second and start fresh after a pause.
  let fpsCap = 0;
  const meter = document.querySelector?.('#fps');
  if (meter) {
    const count = meter.querySelector('b'), line = meter.querySelector('polyline');
    let since, frames = 0, sampleCap = 0;
    const samples = [];
    function clearMeter() {
      since = undefined;
      frames = samples.length = 0;
      meter.hidden = true;
    }
    document.addEventListener('visibilitychange', clearMeter);
    window.addEventListener('pagehide', clearMeter);
    screen.addEventListener('webglcontextlost', clearMeter);
    window.nanhuFrameDrawn = now => {
      if (mode < 0 || document.hidden || graphicsLost) return;
      if (sampleCap !== fpsCap) {
        sampleCap = fpsCap;
        clearMeter();
      }
      if (since === undefined) { since = now; return; }
      frames++;
      const span = now - since;
      if (span < 500) return;
      const fps = Math.round(frames * 1000 / span);
      since = now;
      frames = 0;
      samples.push(fps);
      if (samples.length > 12) samples.shift();
      const plot = samples.length === 1 ? [fps, fps] : samples;
      const peak = Math.max(60, ...samples);
      line.setAttribute('points', plot.map((v,i) =>
        (1 + i * 31 / (plot.length - 1)).toFixed(1) + ',' + (15 - 13*v/peak).toFixed(1)).join(' '));
      // Match the desktop meter. Leave the graph and frame pacing untouched.
      count.textContent = sampleCap && Math.abs(fps - sampleCap) <= 2 ? sampleCap : fps;
      meter.toggleAttribute('data-slow', fps < 30);
      meter.hidden = false;
    };
  }
  function resetMotion() { dx = dy = 0; last = null; }
  function reset() { dragHeld = false; resetMotion(); }
  function updateCursor() {
    screen.style.cursor = mode !== 1 ? 'default' : drag ? (dragHeld ? 'grabbing' : 'grab') : 'none';
    // Until the first game mode arrives, the startup loader owns this status.
    if (mode < 0) return;
    message.textContent = mode === 1 && drag && !eventActive && !showingResult && !touch?.enabled ? '左键拖动视角　·　V 尝试锁定　·　Esc 暂停' : '';
  }
  function fallback(id) {
    if (!pending || id !== serial || !active() || locked()) return;
    pending = false;
    drag = true;
    reset();
    updateCursor();
  }
  function request() {
    if (graphicsLost) return;
    screen.focus({preventScroll:true});
    // Web Audio requires a gesture, including on builds without music.
    if (window.AudioContext) {
      try {
        effects ??= new window.AudioContext();
        if (effects.state === 'suspended') effects.resume().catch(() => {});
      } catch { /* Gameplay is still available without audio output. */ }
    }
    // Unlock audio on the actual gesture, before requesting pointer lock.
    if (mode === 0 && !silent) playSong(true);
    if (locked() || pending || drag) return;
    if (preferDrag || touch?.enabled) { drag = true; reset(); updateCursor(); return; }
    const id = ++serial;
    pending = true;
    reset();
    try {
      const result = screen.requestPointerLock();
      result?.catch(() => fallback(id));
      // Older implementations may return void, with no event for a denied lock.
      setTimeout(() => fallback(id), 450);
    } catch { fallback(id); }
  }
  // A denied lock falls back to dragging, but only V makes that a preference.
  // A countdown can finish outside the browser's user-activation window.
  function restoreLook() {
    if (mode !== 1 || !active() || preferDrag || touch?.enabled || locked() || pending) return;
    drag = false;
    request();
    updateCursor();
  }
  function leave() {
    retryAfterRespawn = false;
    stopMotor();
    stopWind();
    stopVocal();
    ++serial;
    pending = drag = false;
    reset();
    if (locked()) document.exitPointerLock();
    updateCursor();
  }
  // The current renderer cannot rebuild GPU resources in place. Stop the
  // simulation and keep the recovery action outside the inactive canvas UI.
  screen.addEventListener('webglcontextlost', () => {
    graphicsLost = true;
    mode = -1;
    resumeLock = false;
    pauseSong();
    leave();
    touch?.mode(-1);
    document.getElementById('stage').inert = true;
    document.getElementById('name-panel').hidden = true;
    const panel = document.getElementById('graphics-lost');
    panel.hidden = false;
    const reload = panel.querySelector('button');
    reload.onclick = () => location.reload();
    reload.focus({preventScroll:true});
  }, {once:true});
  window.addEventListener('blur', () => { pauseSong(); leave(); });
  window.addEventListener('pagehide', () => { pauseSong(); stopMotor(); stopWind(); stopVocal(); });
  // Keep the gesture, but re-anchor in the new viewport on the next move.
  window.addEventListener('resize', resetMotion);
  document.addEventListener('visibilitychange', () => { if(document.hidden) { pauseSong(); leave(); } });
  document.addEventListener('pointerlockerror', () => fallback(serial));
  document.addEventListener('pointerlockchange', () => {
    reset();
    if (locked()) {
      if (!pending || !active() || (mode >= 2 && !resumeLock)) return leave();
      retryAfterRespawn = pending = drag = false;
    }
    updateCursor();
  });
  function add(x, y) {
    if (Number.isFinite(x) && Number.isFinite(y) && x*x+y*y <= 800*800) {
      dx += x; dy += y;
    }
  }
  touch?.connect(add, reset, request);
  screen.addEventListener('contextmenu', e => e.preventDefault());
  screen.addEventListener('mousedown', e => {
    if (e.button !== 0) return;
    screen.focus({preventScroll:true});
    if (mode === 0) request();
    else if (mode === 1 && drag) {
      dragHeld = true;
      last = [e.clientX, e.clientY];
      updateCursor();
    }
  });
  function endDrag() {
    dragHeld = false;
    last = null;
    updateCursor();
  }
  window.addEventListener('mouseup', e => {
    if (dragHeld && e.button === 0) endDrag();
  });
  window.addEventListener('mousemove', e => {
    if (mode !== 1 || !active()) return;
    if (locked()) add(e.movementX,e.movementY);
    else if (drag && dragHeld) {
      if (!(e.buttons & 1)) return endDrag();
      if (last) add(e.clientX-last[0], e.clientY-last[1]);
      last = [e.clientX,e.clientY];
    }
  },true);
  screen.addEventListener('keydown', e => {
    // Let the browser traverse the canvas in menus. Miniquad's target
    // handler would otherwise cancel Tab and forward it as a game command.
    if (e.code === 'Tab' && mode !== 1) {
      e.stopImmediatePropagation();
      return;
    }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const confirmKey = e.code === 'Enter' || e.code === 'NumpadEnter';
    if (mode === 1 && !e.repeat && eventActive && (confirmKey || e.code === 'KeyR')) {
      restoreLook();
    }
    if (retryAfterRespawn && !e.repeat && /^(Key[WASD]|Space|Arrow\w+)$/.test(e.code)) {
      retryAfterRespawn = false;
      restoreLook();
    }
    if (mode === 1 && !eventActive && !showingResult && e.code === 'KeyV' && !e.repeat && !pending) {
      retryAfterRespawn = false;
      reset();
      if (locked()) {
        preferDrag = drag = true;
        document.exitPointerLock();
      } else {
        preferDrag = drag = false;
        request();
      }
      updateCursor();
    }
    const leavingMap = (mode === 2 || mode === 3) &&
      (/^(KeyM|KeyU|KeyZ|F3|F4|(?:Digit|Numpad)[0-9])$/.test(e.code) || (mode === 3 && e.code === 'KeyL'));
    const leavingJournal = mode === 4 && !screen.dataset.workshopGuide && (e.code === 'F2' || confirmKey || e.code === 'Backspace');
    const leavingLesson = mode === 6 && (e.code === 'F6' || e.code === 'KeyG');
    if ((leavingMap || leavingJournal || leavingLesson) && resumeLock && !e.repeat) {
      // The key gesture is needed to request capture again on browsers.
      request();
    }
    if (confirmKey && mode === 0) request();
    if ((e.code === 'KeyP' || e.code === 'BracketRight' || e.code === 'Backslash') && mode > 0 && mode !== 5 && music.paused) playSong(true);
    if (/^(Key[WASDQEMHFCRTBVZXGLPKIJNYOU]|F1|F2|F3|F4|F5|F6|F8|Comma|Period|Backspace|Backslash|BracketLeft|BracketRight|(?:Digit|Numpad)[0-9]|Space|Enter|NumpadEnter|Home|Tab|Arrow\w+|Shift\w+|Minus|Equal)$/.test(e.code)) e.preventDefault();
  },true);
  miniquad_add_plugin({
    name:'nanhu', version:1, register_plugin({env}) {
      env.sapp_set_cursor_grab = () => {};
      env.nanhu_scene_progress = (ptr, len, completed, total, fraction) => {
        const label = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        const note = completed < total ? '场景准备  ' + (completed + 1) + ' / ' + total : '准备完成';
        window.nanhuBoot?.(label, 68 + 32 * Math.min(1,fraction), note);
      };
      // The shared raid bundle warms up after the title. The library pack is
      // first requested by the library menu. The two prefetches may overlap,
      // but only the reader awaited by Rust owns the retry panel.
      function packReader(name, hash, label) {
        let bytes, fetching = false, waiting = false, failed = false, consumed = false;
        let retrying = false;
        async function fetchPack() {
          if (fetching || consumed || bytes) return;
          fetching = true;
          failed = false;
          const abort = new AbortController();
          const timer = setTimeout(() => abort.abort(), 90000);
          try {
            if (delivery) {
              bytes = await delivery.get(name, retrying);
              return;
            }
            const response = await fetch('./' + name, {signal:abort.signal, cache:retrying ? 'reload' : 'default'});
            if (!response.ok) throw Error('pack');
            const data = new Uint8Array(await response.arrayBuffer());
            const sum = new Uint8Array(await crypto.subtle.digest('SHA-256', data));
            if (Array.from(sum, x => x.toString(16).padStart(2,'0')).join('') !== hash) throw Error('pack');
            bytes = data;
          } catch {
            retrying = true;
            failed = waiting;
            if (waiting) show(true);
          } finally {
            clearTimeout(timer);
            fetching = false;
          }
        }
        function show(error) {
          const panel = document.getElementById('raid-load');
          const retry = panel.querySelector('button');
          panel.hidden = false;
          panel.querySelector('span').textContent = error
            ? label + '加载失败，请检查网络' : '正在加载' + label + '…';
          retry.hidden = !error;
          retry.onclick = error ? () => { show(false); fetchPack(); } : null;
        }
        return (ptr, len) => {
          if (!ptr && len && !waiting && !bytes) {
            waiting = true;
            show(false);
            touch?.mode(0);
          }
          if (!bytes && !fetching && !failed) fetchPack();
          if (!ptr) return bytes?.length || 0;
          if (bytes?.length !== len) return 0;
          new Uint8Array(wasm_memory.buffer, ptr, len).set(bytes);
          consumed = true;
          bytes = null;
          if (waiting) {
            document.getElementById('raid-load').hidden = true;
            // Loading disables touch. Returning to the same menu does not
            // send another Rust mode change, so restore its current input.
            touch?.mode(mode);
            screen.focus({preventScroll:true});
          }
          return len;
        };
      }
      const raidPack = packReader('raid.bin', 'embedded-raid-assets', '奶蛙模型与贴图');
      const fieldPack = packReader('field.bin', 'embedded-field-assets', '图书馆装备');
      env.nanhu_pack = (ptr, len, id) => (id === 1 ? fieldPack : raidPack)(ptr, len);
      // Only an explicit Start/Resume action asks for pointer capture.
      env.nanhu_resume = () => {
        if (mode !== 5) return;
        mode = 0;
        request();
      };
      // Gate just the game callback. Input remains queued in miniquad until
      // the next simulation step, which sees the full elapsed frame time.
      let interval = 0, deadline = 0;
      env.nanhu_fps = fps => {
        fpsCap = fps;
        interval = 1000 / fps;
        deadline = 0;
      };
      window.nanhuFrameDue = now => {
        if (graphicsLost || (delivery && !delivery.allowed())) return false;
        if (!interval) return true;
        if (now + 0.01 < deadline) return false;
        if (!deadline || now - deadline >= interval) deadline = now;
        deadline += interval;
        touch?.trackFrame(now, interval);
        return true;
      };
      const settingsKey = 'nanhu.settings.v1', recordKey = 'nanhu.records.v1';
      const recordWarning = document.getElementById('record-warning');
      // A successful journal write does not clear a failed commit, and a
      // successful commit cannot clear a newer, rejected record submission.
      let recordRejected = false, commitFailed = false;
      let settingsWarning = '', bankWarning = '';
      function warnSettings(text) {
        if (settingsWarning === text) return;
        settingsWarning = text;
        updateSaveWarning();
      }
      function updateSaveWarning() {
        if (!recordWarning) return;
        const text = bankWarning + settingsWarning + (recordRejected ? '新增徽章和成绩尚未保存，正在自动重试。' : '')
          || (commitFailed ? '本机存储暂不可用，正在自动重试保存。' : '');
        if (text && recordWarning.textContent !== text) recordWarning.textContent = text;
        recordWarning.hidden = !text;
      }
      // Inventory and funds form one indivisible snapshot. Combining fields
      // across two runs could duplicate purchases or resurrect spent supplies.
      // Wave checkpoints and personal runs stay on the device. Compare with the
      // original record before replacing it, including when retiring a run.
      const guardKey = 'nanhu.defense.v1';
      env.nanhu_guard_load = (ptr, capacity) => {
        try {
          const raw = window.localStorage.getItem(guardKey);
          if (raw === null) return 0;
          if (!raw || raw.length > 2097152) return -1;
          const bytes = new TextEncoder().encode(raw);
          if (!capacity) return bytes.length;
          if (bytes.length > capacity) return -1;
          new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
          return bytes.length;
        } catch { return -1; }
      };
      env.nanhu_guard_save = (prev, n, ptr, len, bankPtr, bankLen) => {
        try {
          const store = window.localStorage, decoder = new TextDecoder();
          const read = (at, size) => decoder.decode(new Uint8Array(wasm_memory.buffer, at, size));
          const before = n ? read(prev, n) : null, next = read(ptr, len);
          if (pendingBank !== null || bankBusy) return 0;
          if (!walletReadable || store.getItem(guardKey) !== before ||
              store.getItem(bankKey) !== baseline) return -1;
          const balance = bankLen ? read(bankPtr, bankLen) : null;
          store.setItem(guardKey, next);
          if (store.getItem(guardKey) !== next) return -1;
          if (balance !== null) {
            try {
              store.setItem(bankKey, balance);
            } catch {
              // Storage quota can allow the slot but reject the inventory.
              if (store.getItem(guardKey) !== next) return -1;
              if (before === null) store.removeItem(guardKey);
              else store.setItem(guardKey, before);
              return 0;
            }
            if (store.getItem(bankKey) !== balance) return -1;
            baseline = balance;
          }
          return 1;
        } catch { return 0; }
      };
      const bankKey = 'nanhu.extraction.v3';
      let walletReadable = true, baseline = null, pendingBank = null, bankBusy = false, bankRetry = 0;
      function warnBank(text) {
        bankWarning = text;
        updateSaveWarning();
      }
      env.nanhu_bank_load = (ptr, capacity) => {
        try {
          const raw = window.localStorage.getItem(bankKey);
          if (raw === null) return 0;
          if (!raw.length || raw.length > capacity) return -1;
          const bytes = new TextEncoder().encode(raw);
          if (bytes.length > capacity) return -1;
          new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
          baseline = raw;
          return bytes.length;
        } catch {
          walletReadable = false;
          // A failed read is never permission to overwrite an existing save.
          // Only allow a retry against empty storage, never a populated slot.
          warnBank('暂时无法读取仓库，使用临时配置。请恢复存储权限后刷新。');
          return 0;
        }
      };
      env.nanhu_bank_invalid = () => {
        walletReadable = false;
        warnBank('仓库记录无法读取，已保留原记录。本页改动不会保存。');
      };
      function commitBank() {
        if (pendingBank === null || bankBusy) return;
        function write() {
          const store = window.localStorage;
          const current = store.getItem(bankKey);
          if (current !== baseline && current !== pendingBank) {
            pendingBank = null;
            warnBank('其他页面已更新仓库。本页改动未保存，请刷新后继续。');
            return;
          }
          if (current !== pendingBank) store.setItem(bankKey, pendingBank);
          if (store.getItem(bankKey) !== pendingBank) throw new Error('Inventory write failed');
          walletReadable = true;
          baseline = pendingBank;
          pendingBank = null;
          warnBank('');
        }
        function failed() {
          warnBank('仓库改动尚未保存，正在自动重试。');
          if (!bankRetry) bankRetry = setTimeout(() => { bankRetry = 0; commitBank(); }, 2000);
        }
        try {
          const locks = window.navigator?.locks;
          if (!locks?.request) return write();
          bankBusy = true;
          locks.request(bankKey, write).then(() => {
            bankBusy = false;
            commitBank();
          }, () => { bankBusy = false; failed(); });
        } catch { bankBusy = false; failed(); }
      }
      env.nanhu_bank_save = (ptr, len) => {
        pendingBank = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        commitBank();
      };
      window.addEventListener('pageshow', commitBank);
      const defaults = 8 | (10 << 5); // Options::pack: volume 8, sensitivity 10
      let previousSettings = defaults, changes = 0, snapshot, known;
      // A denied cross-tab read must not hit localStorage every render frame.
      let retryChanges = 0;
      function retryRead(mask) {
        if (!retryChanges) setTimeout(() => {
          changes |= retryChanges;
          retryChanges = 0;
        }, 2000);
        retryChanges |= mask;
      }
      // Match Options::unpack before coercion, bitwise merging or journaling.
      function validSettings(n) {
        if (!Number.isInteger(n) || n < 0 || n >= 1 << 18) return false;
        const volume = n & 31, sensitivity = (n >> 5) & 31;
        return volume >= 1 && volume <= 30 && sensitivity >= 3 && sensitivity <= 20;
      }
      function readSettings(text = window.localStorage.getItem(settingsKey)) {
        if (typeof text !== 'string' || !/^\d+$/.test(text)) return 0;
        const n = Number(text);
        return validSettings(n) ? n : 0;
      }
      // Each edit has its own durable key. A tab may disappear before it
      // gets the cross-tab lock. The next tab can finish the same merge.
      const edits = [settingsKey, recordKey].map(key => key + '.pending.');
      // Older tabs overwrite the entire v1 snapshot. Keep a separate copy
      // of progress and only the settings fields edited by this client.
      // One key per field keeps a stale renderer from replacing the whole
      // checkpoint while another renderer is committing a different field.
      const recordGuard = recordKey + '.guard';
      const settingGuard = settingsKey + '.guard.';
      const fields = [31, 31 << 5, 1024, 2048, 4096, 8192, 16384, 32768, 3 << 16];
      let flushing = false, requested = false, lastStamp = 0, retryFlush;
      function changedFields(from, value) {
        let mask = from ^ value;
        for (const field of [31, 31 << 5, 3 << 16]) {
          if (mask & field) mask |= field;
        }
        return mask;
      }
      function combineSettings(old, from, value) {
        const mask = changedFields(from, value);
        return (old & ~mask) | (value & mask);
      }
      function compact(index) {
        const store = window.localStorage;
        const names = Object.keys(store);
        const keys = names.filter(k=>k.startsWith(edits[index])).sort();
        const guarded = index ? names.includes(recordGuard) : names.some(k=>k.startsWith(settingGuard));
        if (!keys.length && !guarded) return;
        const primary = index ? recordKey : settingsKey;
        const rawValue = store.getItem(primary);
        let value = index ? readRecords(rawValue) : readSettings(rawValue);
        if (!value && !keys.length) return;
        let mask = 0;
        if (index) {
          const saved = readRecords(store.getItem(recordGuard));
          if (saved) value = mergeRecords(saved, value);
        } else {
          value ||= defaults;
          if (guarded) for (const field of fields) {
            const saved = readSettings(store.getItem(settingGuard + field));
            if (saved) value = (value & ~field) | (saved & field);
          }
        }
        const applied = [];
        for (const key of keys) {
          const raw = store.getItem(key);
          if (!raw) continue;
          if (index) {
            const row = readRecords(raw);
            if (!row) continue;
            value = mergeRecords(row, value);
          } else {
            const pair = raw.split(',');
            if (pair.length !== 2) continue;
            const [from, to] = pair.map(t=>readSettings(t));
            if (!from || !to) continue;
            mask |= changedFields(from, to);
            value = combineSettings(value, from, to);
          }
          applied.push(key);
        }
        if (!applied.length && !guarded) return;
        const next = JSON.stringify(value);
        // Only update fields that were actually edited. On interruption the
        // pending entries remain until both the checkpoint and v1 are durable.
        if (index) {
          if (store.getItem(recordGuard) !== next) store.setItem(recordGuard, next);
        } else {
          for (const field of fields) {
            if (mask & field) store.setItem(settingGuard + field, next);
          }
        }
        if (rawValue !== next) store.setItem(primary, next);
        for (const key of applied) store.removeItem(key);
        if (applied.length || rawValue !== next) changes |= 1 << index;
      }
      function flush() {
        if (flushing) { requested = true; return; }
        flushing = true;
        clearTimeout(retryFlush);
        let failed = false;
        const work = () => {
          for (const index of [0,1]) {
            try { compact(index); }
            catch { failed = true; }
          }
        };
        Promise.resolve().then(() => window.navigator?.locks?.request
          ? window.navigator.locks.request('nanhu:save-v1', work) : work())
          .catch(work).finally(()=>{
            flushing = false;
            if (commitFailed !== failed) {
              commitFailed = failed;
              updateSaveWarning();
            }
            if (requested) { requested = false; flush(); }
            else if (failed) retryFlush = setTimeout(flush, 2000);
          });
      }
      function stageEdit(index, edit) {
        // No shared scratch key: different renderer processes can observe
        // stale localStorage values even inside one synchronous JS task.
        lastStamp = Math.max(lastStamp+1,Math.floor((performance.timeOrigin+performance.now())*1000));
        const key = edits[index] + lastStamp + '.' + crypto.randomUUID();
        window.localStorage.setItem(key, edit);
        flush();
      }
      const journal = typeof window.crypto?.randomUUID === 'function';
      if (journal) flush();
      // A separate, optional cursor. No changes to progress or synchronized preferences.
      env.nanhu_sky_history = value => {
        try {
          const key = 'nanhu.sky.v1';
          if (value === -1) {
            const raw = window.localStorage.getItem(key);
            return /^[1-9][0-9]{0,6}$/.test(raw) && Number(raw) <= 4194304 ? Number(raw) : 0;
          }
          if (!Number.isInteger(value) || value <= 0 || value > 4194304) return 0;
          window.localStorage.setItem(key, String(value));
          return 1;
        } catch { return 0; }
      };
      // Same device/browser profile as game preferences. Never copy the leaderboard key.
      env.nanhu_look = value => {
        const key = 'nanhu.look.v1';
        try {
          if (value === -1) {
            const raw = window.localStorage.getItem(key);
            return /^[12][0-9]{9}$/.test(raw) && +raw <= 0x7fffffff ? +raw : 0;
          }
          if (!Number.isInteger(value) || value < 0x40000000 || value > 0x7fffffff) return 0;
          window.localStorage.setItem(key, String(value));
          return 1;
        } catch { return 0; }
      };
      env.nanhu_preferences = value => {
        if (value !== -1 && !validSettings(value)) {
          warnSettings('设置格式无效，未保存。');
          return 0;
        }
        try {
          const old = readSettings();
          if (value < 0) {
            if (old) previousSettings = old;
            return old;
          }
          if (journal) {
            stageEdit(0,previousSettings + ',' + value);
          } else {
            const next = combineSettings(old || defaults,previousSettings,value);
            window.localStorage.setItem(settingsKey,String(next));
            if (next !== value) changes |= 1;
          }
          previousSettings = value;
          warnSettings('');
          return 1;
        } catch {
          if (value < 0) retryRead(1);
          else warnSettings('设置尚未保存，正在自动重试。');
          return 0;
        }
      };
      function readRecords(text = window.localStorage.getItem(recordKey)) {
        let row;
        try { row = JSON.parse(text); } catch { return null; }
        if (!Array.isArray(row) || row.length !== 3) return null;
        return row.map((n, i) => Number.isInteger(n) && n >= 0 && n <= (i ? 8640000 : 63) ? n : 0);
      }
      function mergeRecords(row, old) {
        if (!old) return row;
        const best = (a, b) => a && b ? Math.min(a, b) : a || b;
        return [row[0] | old[0], best(row[1],old[1]), best(row[2],old[2])];
      }
      env.nanhu_record = i => {
        try {
          const row = snapshot || readRecords();
          if (i === 2) snapshot = undefined;
          known = row;
          return row?.[i] ?? 0;
        } catch {
          retryRead(2);
          return 0;
        }
      };
      env.nanhu_store = (badges, lap, trial) => {
        try {
          const local = [badges, lap, trial];
          const next = mergeRecords(mergeRecords(local, known), readRecords());
          if (journal) stageEdit(1,JSON.stringify(next));
          else window.localStorage.setItem(recordKey, JSON.stringify(next));
          known = next;
          if (next.some((v,i)=>v !== local[i])) changes |= 2;
          recordRejected = false;
          updateSaveWarning();
          return 1;
        } catch {
          recordRejected = true;
          updateSaveWarning();
          return 0;
        }
      };
      // Never call WASM from a storage handler. The frame loop consumes a
      // validated snapshot after local edits and transient write failures settle.
      window.addEventListener('storage', e => {
        if (journal && e.newValue && (e.key === settingsKey || e.key === recordKey ||
            e.key === recordGuard || e.key?.startsWith(settingGuard) || edits.some(prefix=>e.key?.startsWith(prefix)))) flush();
        if (e.key === settingsKey) changes |= 1;
        if (e.key === recordKey) {
          // The event can contain progress already overwritten by this tab
          // before the storage notification arrived. Keep both contributions.
          const row = readRecords(e.newValue);
          if (row) {
            known = mergeRecords(row, known);
            changes |= 2;
          }
        }
      });
      env.nanhu_storage_changes = ready => {
        // SaveState also clears its retry when the user undoes an edit.
        // Bit 0 means there is no pending settings edit or active slider.
        if (ready & 1) warnSettings('');
        if (flushing) return 0;
        let apply = changes & ready;
        changes &= ~apply;
        if (apply & 2) {
          try {
            const current = readRecords();
            if (current) {
              const next = mergeRecords(current, known);
              // Repair a racing write only when it actually lost progress.
              if (next.some((v,i)=>v !== current[i])) {
                if (journal) stageEdit(1,JSON.stringify(next));
                else window.localStorage.setItem(recordKey, JSON.stringify(next));
              }
              snapshot = next;
            } else apply &= ~2;
          } catch {
            retryRead(2);
            apply &= ~2;
          }
        }
        return apply;
      };
      function sound(ptr, count, rate) {
        const buffer = effects.createBuffer(1, count, rate);
        buffer.copyToChannel(new Float32Array(wasm_memory.buffer, ptr, count), 0);
        const source = effects.createBufferSource();
        source.buffer = buffer;
        return source;
      }
      env.nanhu_wind = (ptr, count, rate, gain) => {
        if (gain <= 0 || mode !== 1 || !active() || effects?.state !== 'running') return stopWind();
        if (!wind) {
          const source = sound(ptr, count, rate);
          const level = effects.createGain();
          level.gain.value = 0;
          source.loop = true;
          source.connect(level);
          level.connect(effects.destination);
          source.start();
          wind = {source, level};
        }
        wind.level.gain.setTargetAtTime(gain, effects.currentTime, 0.025);
      };
      env.nanhu_motor = (ptr, count, rate, gain, speed) => {
        if (gain <= 0 || mode !== 1 || !active() || effects?.state !== 'running') return stopMotor();
        if (!motor) {
          const source = sound(ptr, count, rate);
          const level = effects.createGain();
          level.gain.value = 0;
          source.loop = true;
          source.connect(level);
          level.connect(effects.destination);
          source.start();
          motor = {source, level};
        }
        motor.level.gain.setTargetAtTime(gain, effects.currentTime, 0.03);
        motor.source.playbackRate.setTargetAtTime(speed, effects.currentTime, 0.025);
      };
      env.nanhu_vocal = (ptr, count, rate, gain, offset) => {
        if (gain <= 0 || mode !== 1 || !active() || effects?.state !== 'running') return stopVocal();
        const now = effects.currentTime;
        if (vocal && Math.abs(now - vocal.start - offset) > 0.14) stopVocal();
        if (!vocal) {
          const source = sound(ptr, count, rate);
          const level = effects.createGain();
          level.gain.value = 0;
          source.connect(level);
          level.connect(effects.destination);
          source.start(0, offset);
          vocal = {source, level, start: now - offset};
        }
        vocal.level.gain.setTargetAtTime(gain, now, 0.018);
      };
      env.nanhu_thump = (ptr, count, rate) => {
        if (mode !== 1 || !active() || effects?.state !== 'running') return;
        const hit = sound(ptr, count, rate);
        hit.connect(effects.destination);
        hit.start();
      };
      let musicTrack = -1;
      env.nanhu_music = (gain, enabled = 1, track = 0) => {
        if (!enabled) return 0;
        const nextTrack = (track | 0) === 1 ? 1 : 0;
        const src = nextTrack === 1 ? './zhuoyue.mp3' : './bgm_nanhu.mp3';
        if (musicTrack !== nextTrack) {
          musicTrack = nextTrack;
          music.src = src;
          music.load();
        }
        if (mode > 0 && mode !== 5) silent = gain <= 0;
        if (!active() || mode <= 0 || mode === 5 || silent) {
          if (!(pending && mode === 0 && active())) pauseSong();
        } else {
          const level = Math.max(0, Math.min(0.3, gain));
          if (music.volume !== level) music.volume = level;
          playSong();
        }
        return music.error || blocked ? 0 : 1;
      };
      // Static strings from the compiled inventory. Decode only on item changes.
      let lastItem = null;
      env.nanhu_solo_item = (ptr, len, reserve, capacity) => {
        if (!touch?.enabled || (lastItem?.ptr === ptr && lastItem.reserve === reserve &&
            lastItem.capacity === capacity)) return;
        const name = lastItem?.ptr === ptr ? lastItem.name :
          new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        lastItem = {ptr, name, reserve, capacity};
        touch.soloItem(lastItem);
      };
      env.nanhu_touch = flags => {
        // Queries and negative UI codes do not change the result state.
        if (flags >= 0 && showingResult !== Boolean(flags & 256)) {
          showingResult = Boolean(flags & 256);
          updateCursor();
        }
        // Query calls (-3, -4) must not move the FPS widget between frames.
        if (flags === -1 || flags === -2 || flags === -5 || flags === -6 || flags === -7 || flags === -8 || flags === -9 || flags === -12 || flags === -15) {
          const page = flags === -1 ? 'title' : flags === -6 ? 'workshop' : flags === -7 ? 'about' : flags === -8 ? 'depot' : flags === -9 ? 'library' : flags === -12 ? 'notices' : flags === -15 ? 'fitting' : 'panel';
          if (screen.dataset.menuPage !== page) {
            if (page === 'about') {
              screen.setAttribute('aria-description', '关于项目。流年酱（总负责人，打开 GitHub 主页），Blueberry（图书馆攻防），陈(ง •̀_•́)ง（武理飞车 创始人）。联系 QQ 3510858636。用上下键选择个人主页、项目地址或返回，回车确认。');
            } else if (screen.dataset.menuPage === 'about') {
              screen.removeAttribute('aria-description');
            }
            if (page !== 'notices' && screen.dataset.menuPage === 'notices') closeReader();
            screen.dataset.menuPage = page;
          }
        }
        return touch?.state(flags) ?? 0;
      };
      env.nanhu_status = () => !active() ? -1 : locked() && !drag ? 1 : drag || (pending && mode === 1) ? 2 : 0;
      env.nanhu_dx = () => {const x=dx; dx=0; return x;};
      env.nanhu_dy = () => {const y=dy; dy=0; return y;};
      env.nanhu_event = ending => {
        eventActive = Boolean(ending);
        reset();
        retryAfterRespawn = !eventActive && mode === 1 && active() && !locked() && !preferDrag && !touch?.enabled;
        if (retryAfterRespawn) restoreLook();
        updateCursor();
      };
      env.nanhu_mode = value => {
        if (graphicsLost) return;
        const prev = mode;
        if (value === 5 || value === 7) eventActive = false;
        if (value >= 2 && prev < 2) resumeLock = locked() && !drag;
        if (mode === 5 && value !== 5) closeReader();
        mode = value;
        touch?.mode(value);
        if (mode !== 1) stopVocal();
        if (mode === 0 || mode === 5) pauseSong();
        screen.dataset.mode = ['paused','playing','map','map','journal','menu','lesson','planning'][mode];
        reset();
        // Focusing an inactive frame here steals focus and re-enters WASM
        // through its window focus callback while the game is borrowing it.
        if (mode === 5 && active() && !screen.closest?.("[inert]")) screen.focus({preventScroll:true});
        if (mode !== 1) leave();
        else {
          // Rust confirms the end of construction after the descent. Enter
          // and digit keys alone may still belong to the card picker.
          if (prev === 7 && resumeLock && active()) request();
          // A map can close between browser gestures. Never fight the user's Esc.
          if (prev >= 2 && !locked() && !pending) drag = true;
          updateCursor();
        }
      };
      let updStatus = 0, updVer = '', updSizeKb = 0, updCode = 0;
      let updUrl = 'https://app.liunianai.cn/apps/wuli-life-nanhu';
      let notices = [], visibleNotice = null, pageStep = 0, swipe = null;
      const reader = document.getElementById('notices');
      const launch = document.getElementById('open-notices');
      const article = reader.querySelector('article');
      const pager = reader.querySelector('nav');
      const closeReader = () => {
        reader.hidden = true;
        visibleNotice = swipe = null;
        pageStep = 0;
      };
      const setNotices = rows => {
        // Only use plain text. Keep the matching link with each sorted item.
        const str = x => typeof x === 'string' ? x.trim() : '';
        notices = (Array.isArray(rows) ? rows : [])
          .filter(a => a && a.enabled !== false)
          .map(a => ({
            id:str(a.id), title:str(a.title),
            body:str(a.body) || str(a.content) || str(a.message),
            url:isSafeHttpsUrl(str(a.action_url)) ? str(a.action_url) : '',
            icon:str(a.icon) || str(a.level) || 'info',
            priority:Math.trunc(Number(a.priority)) || 0
          }))
          .filter(a => a.title || a.body)
          .sort((a,b) => b.priority - a.priority).slice(0,30);
        launch.hidden = !notices.length;
        closeReader();
      };
      const step = direction => {
        if (reader.hidden || !active() || notices.length < 2) return;
        pageStep = (pageStep + direction) % notices.length;
      };
      // Touch browsers may drop the synthesized click immediately after
      // scrolling. Commit once on a real release inside the same button.
      function bindStep(button, direction) {
        button.addEventListener('touchstart', e => e.preventDefault(), {passive:false});
        button.addEventListener('pointerup', e => {
          if (!e.isPrimary || e.pointerType !== 'touch') return;
          if (document.elementFromPoint(e.clientX,e.clientY) === button) step(direction);
        });
        button.addEventListener('click', e => {
          if (e.pointerType !== 'touch' && !e.sourceCapabilities?.firesTouchEvents) step(direction);
        });
      }
      bindStep(pager.querySelector('button:first-child'),-1);
      bindStep(pager.querySelector('button:last-child'),1);
      reader.addEventListener('keydown', e => {
        if (e.altKey || e.ctrlKey || e.metaKey) return;
        if (e.code === 'Escape') {
          screen.focus({preventScroll:true});
          screen.dispatchEvent(new KeyboardEvent('keydown',{code:'Escape',bubbles:true}));
          screen.dispatchEvent(new KeyboardEvent('keyup',{code:'Escape',bubbles:true}));
        } else if (['ArrowLeft','KeyA','ArrowRight','KeyD'].includes(e.code)) {
          if (!e.repeat) step(e.code === 'ArrowLeft' || e.code === 'KeyA' ? -1 : 1);
        } else return;
        e.preventDefault();
        e.stopPropagation();
      });
      // In portrait the entire stage is rotated. Measure drags in its axes,
      // not the device axes. A cancelled gesture must never change pages.
      const delta = e => {
        const x = e.clientX - swipe.x, y = e.clientY - swipe.y;
        return swipe.rotated ? [y,-x] : [x,y];
      };
      const cancelSwipe = () => { swipe = null; };
      article.addEventListener('pointerdown', e => {
        if (!e.isPrimary || e.button !== 0) return cancelSwipe();
        if (e.pointerType === 'mouse') return;
        swipe = {id:e.pointerId,x:e.clientX,y:e.clientY,top:article.scrollTop,
          rotated:touch?.rotated};
        article.setPointerCapture(e.pointerId);
      });
      article.addEventListener('pointermove', e => {
        if (swipe?.id !== e.pointerId) return;
        const [dx,dy] = delta(e);
        if (!swipe.axis && Math.max(Math.abs(dx),Math.abs(dy)) > 8)
          swipe.axis = Math.abs(dx) > 1.4*Math.abs(dy) ? 'page' : 'scroll';
        if (swipe.axis === 'scroll') article.scrollTop = swipe.top - dy;
      });
      article.addEventListener('pointerup', e => {
        if (swipe?.id !== e.pointerId) return;
        const [dx,dy] = delta(e);
        if (swipe.axis !== 'scroll' && Math.abs(dx) >= 42 && Math.abs(dx) > 1.4*Math.abs(dy))
          step(dx < 0 ? 1 : -1);
        cancelSwipe();
      });
      for (const event of ['pointercancel','lostpointercapture']) article.addEventListener(event,cancelSwipe);
      const resetReaderInput = () => { cancelSwipe(); pageStep = 0; };
      for (const event of ['blur','resize','pagehide']) window.addEventListener(event,resetReaderInput);
      document.addEventListener('visibilitychange',resetReaderInput);
      let updChangelog = '', updMaintMsg = '';
      const isSafeHttpsUrl = raw => {
        if (typeof raw !== 'string' || !raw.startsWith('https://')) return false;
        for (let i = 0; i < raw.length; i++) {
          const code = raw.charCodeAt(i);
          if (code < 32 || code === 127) return false;
        }
        return true;
      };
      const writeUtf8 = (str, ptr, cap) => {
        const bytes = new TextEncoder().encode(str || '');
        let n = Math.min(bytes.length, cap);
        while (n > 0 && n < bytes.length && (bytes[n] & 0xC0) === 0x80) n--;
        new Uint8Array(wasm_memory.buffer, ptr, n).set(bytes.subarray(0, n));
        return n;
      };
      const resetNotices = () => {
        setNotices([]);
        updChangelog = '';
        updMaintMsg = '';
      };
      let preloadStarted = false;
      env.nanhu_update_check = () => {
        if (delivery && !preloadStarted) {
          preloadStarted = true;
          setTimeout(() => delivery.whenActive(() => raidPack(0, 0)), 250);
        }
        if (updStatus === 1) return;
        updStatus = 1;
        fetch('https://app.liunianai.cn/api/v1/app/bootstrap?channel=stable', {
          headers: {
            'X-App-Package': 'cn.liunianai.wulilife.nanhu',
            'X-App-Version-Code': '1950',
            'X-App-Version-Name': '1.9.5',
          },
        }).then(r => r.json()).then(json => {
          const data = json?.ok ? json.data : null;
          if (!data) { resetNotices(); updStatus = 6; return; }
          const u = data.update || {};
          updVer = String(u.version_name || '1.9.5');
          updCode = Number(u.version_code || 0) >>> 0;
          updSizeKb = Math.round(Number(u.file_size || 0) / 1024) >>> 0;
          const rawUrl = String(u.download_url || '').trim();
          updUrl = isSafeHttpsUrl(rawUrl) ? rawUrl : 'https://app.liunianai.cn/apps/wuli-life-nanhu';
          setNotices(data.announcements);
          updChangelog = String(u.changelog || '').trim();
          updMaintMsg = String(data.maintenance?.message || data.config?.maintenance?.message || '').trim();
          if ((u.has_update || updCode > 1950) && updVer) {
            updStatus = (u.is_forced || data.force_update) ? 4 : 3;
          } else if (data.maintenance?.enabled) {
            updStatus = 5;
          } else {
            updStatus = 2;
          }
        }).catch(() => { resetNotices(); updStatus = 6; });
      };
      env.nanhu_update_status = () => updStatus;
      env.nanhu_update_size = () => updSizeKb;
      env.nanhu_update_code = () => updCode;
      env.nanhu_update_version = (ptr, cap) => writeUtf8(updVer, ptr, cap);
      env.nanhu_notice_count = () => notices.length;
      env.nanhu_notice_field = (index, field, ptr, cap) => {
        const a = notices[index];
        if (!a) return 0;
        return writeUtf8([a.id,a.title,a.body,a.url,a.icon,String(a.priority)][field], ptr, cap);
      };
      env.nanhu_notice_step = () => {
        const n = pageStep;
        pageStep = 0;
        return n;
      };
      env.nanhu_notice_page = (index, left) => {
        const a = notices[index];
        if (!a) return closeReader();
        const x = (100 * left).toFixed(2) + '%';
        if (x !== reader.style.left) reader.style.left = x;
        if (a === visibleNotice) return;
        visibleNotice = a;
        swipe = null;
        reader.hidden = false;
        reader.dataset.page = String(index + 1);
        reader.querySelector('#notice-count').textContent = (index + 1) + ' / ' + notices.length;
        const title = article.querySelector('h2');
        title.hidden = !a.title;
        title.textContent = a.title;
        article.querySelector('p').textContent = a.body;
        article.scrollTop = 0;
        pager.hidden = notices.length < 2;
      };
      env.nanhu_update_changelog = (ptr, cap) => writeUtf8(updChangelog, ptr, cap);
      env.nanhu_update_maint_msg = (ptr, cap) => writeUtf8(updMaintMsg, ptr, cap);
      env.nanhu_open_notice_url = index => {
        const notice = notices[index];
        const open = () => {
          if (mode === 5 && active() && !reader.hidden && notice === visibleNotice && isSafeHttpsUrl(notice?.url))
            window.open(notice.url, '_blank', 'noopener,noreferrer');
        };
        if (touch?.enabled) touch.onMenuRelease(open);
        else open();
      };
      // The mobile canvas may be oversampled and scaled back down with CSS.
      env.nanhu_guide_font = base => {
        const ratio = screen.clientWidth / Math.max(1,screen.parentElement.clientWidth);
        const rem = parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
        return Math.max(base,15*ratio) * Math.max(1,rem/16);
      };
      env.nanhu_workshop_guide = open => {
        if (open) screen.dataset.workshopGuide = 'open';
        else delete screen.dataset.workshopGuide;
      };
      env.nanhu_open_about = repository => {
        if (repository !== 0 && repository !== 1) return;
        const onAbout = () => mode === 5 && screen.dataset.menuPage === 'about' && active();
        if (!onAbout()) return;
        const url = repository ? 'https://github.com/Liunian520/wuli-life-nanhu' : 'https://github.com/Liunian520';
        const open = () => {
          if (onAbout()) window.open(url, '_blank', 'noopener,noreferrer');
        };
        if (touch?.enabled) touch.onMenuRelease(open);
        else open();
      };
      env.nanhu_open_workshop = proposal => {
        if (!screen.dataset.workshopGuide || (mode !== 4 && mode !== 5)) return;
        const path = proposal ? 'issues/new?template=workshop.yml' : 'tree/main/workshop';
        const open = () => {
          if (screen.dataset.workshopGuide && active() && (mode === 4 || mode === 5))
            window.open('https://github.com/Liunian520/wuli-life-nanhu/' + path, '_blank', 'noopener,noreferrer');
        };
        if (touch?.enabled) touch.onMenuRelease(open);
        else open();
      };
      env.nanhu_open_update = () => {
        const target = isSafeHttpsUrl(updUrl) ? updUrl : 'https://app.liunianai.cn/apps/wuli-life-nanhu';
        window.open(target, '_blank', 'noopener,noreferrer');
      };
      const localBoard = location.origin === 'http://127.0.0.1:19792';
      env.nanhu_lb_local = () => Number(localBoard);
      const responses = new Map();
      let sequence = 0;
      env.nanhu_lb_device = (ptr, cap) => {
        try {
          const storage = window.localStorage;
          const key = 'nanhu.leaderboard.device.v1';
          let value = storage.getItem(key);
          if (value === null) {
            const bytes = window.crypto.getRandomValues(new Uint8Array(32));
            value = Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
            storage.setItem(key, value);
            value = storage.getItem(key);
          }
          return /^[a-f0-9]{64}$/.test(value) ? writeUtf8(value, ptr, cap) : 0;
        } catch { return 0; }
      };
      env.nanhu_lb_raster = (ptr, len, out, w, h) => {
        const text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        const label = document.createElement('canvas');
        label.width = w;
        label.height = h;
        const ctx = label.getContext('2d');
        ctx.fillStyle = '#fff';
        ctx.font = '500 36px system-ui, "Microsoft YaHei", sans-serif';
        ctx.fillText(text, 0, 36);
        new Uint8Array(wasm_memory.buffer, out, w*h*4).set(ctx.getImageData(0, 0, w, h).data);
      };
      // No browser prompt: embedded browsers may suppress it, and the
      // frame that handles a menu selection isn't a keyboard gesture.
      const panel = document.getElementById('name-panel');
      const field = document.getElementById('nickname');
      const hint = document.getElementById('name-hint');
      const help = hint.textContent;
      let answer, composing = false;
      const closeName = value => {
        if (panel.hidden) return;
        answer = value;
        panel.hidden = true;
        document.getElementById('stage').inert = false;
        screen.focus({preventScroll:true});
      };
      const fitName = () => {
        const vv = window.visualViewport;
        if (!vv || panel.hidden) return;
        Object.assign(panel.style, {left:vv.offsetLeft+'px', top:vv.offsetTop+'px',
          width:vv.width*vv.scale+'px', height:vv.height*vv.scale+'px',
          transformOrigin:'0 0',transform:'scale('+(1/vv.scale)+')'});
      };
      window.visualViewport?.addEventListener('resize',fitName);
      window.visualViewport?.addEventListener('scroll',fitName);
      for (const kind of ['paste','cut','copy','keypress','keyup']) {
        panel.addEventListener(kind,e => e.stopPropagation());
      }
      field.addEventListener('compositionstart',() => {composing = true;});
      field.addEventListener('compositionend',() => {composing = false;});
      panel.addEventListener('keydown',e => {
        e.stopPropagation();
        if (composing || e.isComposing || e.keyCode === 229) return;
        if (e.key === 'Escape') { e.preventDefault(); closeName(null); }
      });
      document.getElementById('name-form').addEventListener('submit', e => {
        e.preventDefault();
        if (composing || panel.hidden) return;
        const value = field.value.trim();
        if (!/^[a-zA-Z0-9\u4e00-\u9fff]{2,12}$/.test(value)) {
          hint.textContent = '请输入 2 至 12 个汉字、英文字母或数字';
          hint.classList.add('error');
          field.focus();
          return;
        }
        closeName(value);
      });
      document.getElementById('name-cancel').addEventListener('click', () => closeName(null));
      env.nanhu_lb_open_name = (ptr,len) => {
        answer = undefined;
        composing = false;
        field.value = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer,ptr,len));
        hint.textContent = help;
        hint.classList.remove('error');
        panel.hidden = false;
        document.getElementById('stage').inert = true;
        fitName();
        field.focus({preventScroll:true});
        field.select();
      };
      env.nanhu_lb_name = (ptr,cap) => {
        if (answer === undefined) return -2;
        const value = answer;
        answer = undefined;
        return value === null ? -1 : writeUtf8(value,ptr,cap);
      };
      env.nanhu_lb_start = (ptr, len) => {
        const id = ++sequence;
        const request = JSON.parse(new TextDecoder().decode(new Uint8Array(wasm_memory.buffer,ptr,len)));
        if (!request.path.startsWith('/api/v1/app/leaderboards/') || request.path.includes('..')) {
          responses.set(id, {status:-1});
          return id;
        }
        const headers = {
          'X-App-Package':'cn.liunianai.wulilife.nanhu',
          'X-App-Version-Code':'1950',
          'X-App-Version-Name':'1.9.5',
          'X-App-Channel':'stable',
          'Accept':'application/json',
          ...request.headers
        };
        if (headers['X-LB-Device-Key'] && (localBoard || request.path !== '/api/v1/app/leaderboards/device-session')) {
          responses.set(id, {status:-1});
          return id;
        }
        const ctrl = new AbortController();
        const timeout = setTimeout(() => ctrl.abort(), 18000);
        const options = {headers, cache:'no-store', credentials:'omit', redirect:'error', signal:ctrl.signal};
        if (request.body !== null) {
          options.method = 'POST';
          headers['Content-Type'] = 'application/json';
          options.body = JSON.stringify(request.body);
        }
        fetch((localBoard ? '' : 'https://app.liunianai.cn') + request.path, options)
          .then(async r => responses.set(id, {status:r.status, text:await r.text()}))
          .catch(() => responses.set(id, {status:-1}))
          .finally(() => clearTimeout(timeout));
        return id;
      };
      env.nanhu_lb_status = id => responses.get(id)?.status ?? 0;
      env.nanhu_lb_read = (id, ptr, cap) => {
        const result = responses.get(id);
        responses.delete(id);
        return writeUtf8(result?.text, ptr, cap);
      };

    }
  });
  function startupNotice(text) {
    message.setAttribute('data-stopped', '');
    message.setAttribute('role', 'alert');
    message.textContent = text;
  }
  const fail = () => startupNotice('游戏加载失败，请检查网络和游戏文件后刷新页面。');
  // Miniquad catches compilation and initialization errors internally.
  const start = source => load(source, fail);
  if (location.protocol === 'file:') {
    startupNotice('请通过网页服务器打开游戏');
  } else {
    window.addEventListener('error', fail);
    window.addEventListener('unhandledrejection', fail);
    if (delivery) delivery.start(start);
    else if (location.origin === 'https://app.liunianai.cn') fail();
    else {
      window.nanhuBoot?.('正在启动游戏引擎', 4, '正在读取本地构建');
      start('./nanhu.wasm?v=184-field');
    }
  }
})();
