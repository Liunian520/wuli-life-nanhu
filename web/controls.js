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
  let mode = -1, eventActive = false, drag = false, last = null, pending = false, serial = 0;
  let dx = 0, dy = 0, dragHeld = false, preferDrag = false, resumeLock = false;
  let effects, motor, ambience;
  let saveVisibility;
  function stopAmbient() {
    if (!ambience) return;
    const {source, level} = ambience;
    ambience = undefined;
    try { source.stop(); } catch { /* Already ended. */ }
    source.disconnect?.();
    level.disconnect?.();
  }
  // These banks own only the ordinary paper and roaming PCM sources.
  // Natural completion and forced retirement both release their own node.
  const paperSources = new Set();
  const roamingSources = new Set();
  const rainContactSources = new Set();
  function releaseOrdinary(bank, source, stop) {
    if (!bank.delete(source)) return;
    source.onended = null;
    if (stop) {
      try { source.stop(); } catch { /* The source may have ended already. */ }
    }
    try { source.disconnect?.(); } catch { /* Already disconnected. */ }
  }
  function stopOrdinary(bank) {
    for (const source of bank) releaseOrdinary(bank, source, true);
  }
  function stopPaperFoley() { stopOrdinary(paperSources); }
  function stopRoamingFoley() { stopOrdinary(roamingSources); stopOrdinary(rainContactSources); }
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
    message.textContent = mode === 1 && drag && !eventActive && !touch?.enabled ? '左键拖动视角　·　V 尝试锁定　·　Esc 暂停' : '';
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
  function leave() {
    stopMotor();
    stopRoamingFoley();
    stopAmbient();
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
    stopPaperFoley();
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
  window.addEventListener('blur', () => { pauseSong(); stopPaperFoley(); leave(); });
  window.addEventListener('pagehide', () => { pauseSong(); stopMotor(); stopPaperFoley(); stopRoamingFoley(); stopAmbient(); });
  // Keep the gesture, but re-anchor in the new viewport on the next move.
  window.addEventListener('resize', resetMotion);
  document.addEventListener('visibilitychange', () => {
    if(document.hidden) { pauseSong(); stopPaperFoley(); leave(); }
    saveVisibility?.();
  });
  document.addEventListener('pointerlockerror', () => fallback(serial));
  document.addEventListener('pointerlockchange', () => {
    reset();
    if (locked()) {
      if (!pending || !active() || (mode >= 2 && !resumeLock)) return leave();
      pending = drag = false;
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
    if (mode === 1 && e.code === 'KeyV' && !e.repeat && !pending) {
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
      (/^(KeyM|KeyU|KeyZ|F3|F4|Digit[0-9])$/.test(e.code) || (mode === 3 && e.code === 'KeyL'));
    const leavingJournal = mode === 4 && !screen.dataset.workshopGuide && (e.code === 'F2' || e.code === 'Enter' || e.code === 'Backspace');
    const leavingLesson = mode === 6 && (e.code === 'F6' || e.code === 'KeyG');
    if ((leavingMap || leavingJournal || leavingLesson) && resumeLock && !e.repeat) {
      // The key gesture is needed to request capture again on browsers.
      request();
    }
    if (e.code === 'Enter' && mode === 0) request();
    if ((e.code === 'KeyP' || e.code === 'BracketRight' || e.code === 'Backslash') && mode > 0 && mode !== 5 && music.paused) playSong(true);
    if (/^(Key[WASDQEMHFCRTBVZXGLPKIJNYOU]|F1|F2|F3|F4|F5|F6|F8|Comma|Period|Backspace|Backslash|BracketLeft|BracketRight|Digit[0-9]|Space|Enter|Tab|Arrow\w+|Shift\w+|Minus|Equal)$/.test(e.code)) e.preventDefault();
  },true);
  miniquad_add_plugin({
    name:'nanhu', version:1, register_plugin({env}) {
      env.sapp_set_cursor_grab = () => {};
      env.nanhu_scene_progress = (ptr, len, completed, total, fraction) => {
        const label = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        const note = completed < total ? '场景准备  ' + (completed + 1) + ' / ' + total : '准备完成';
        window.nanhuBoot?.(label, 68 + 32 * Math.min(1,fraction), note);
      };
      // Start once when the title is interactive. The character picker shares
      // any outstanding request, including a retry of a failed background fetch.
      const raidHash = 'embedded-raid-assets';
      let packed, fetching = false, waiting = false, failed = false, consumed = false;
      async function fetchPack() {
        if (fetching || consumed || packed) return;
        fetching = true;
        failed = false;
        const abort = new AbortController();
        const timer = setTimeout(() => abort.abort(), 90000);
        const panel = document.getElementById('raid-load');
        const status = panel.querySelector('span'), retry = panel.querySelector('button');
        retry.hidden = true;
        status.textContent = '正在加载奶蛙模型与贴图…';
        try {
          if (delivery) {
            packed = await delivery.get('raid.bin', !!retry.onclick);
            return;
          }
          const response = await fetch('./raid.bin', {signal:abort.signal, cache:retry.onclick ? 'reload' : 'default'});
          if (!response.ok) throw Error('pack');
          const bytes = new Uint8Array(await response.arrayBuffer());
          const sum = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
          if (Array.from(sum, x => x.toString(16).padStart(2,'0')).join('') !== raidHash) throw Error('pack');
          packed = bytes;
        } catch {
          failed = waiting;
          status.textContent = '奶蛙资源加载失败，请检查网络';
          retry.hidden = false;
          retry.onclick = fetchPack;
        } finally {
          clearTimeout(timer);
          fetching = false;
        }
      }
      env.nanhu_pack = (ptr, len) => {
        if (!packed && !fetching && !failed) fetchPack();
        if (!ptr) {
          if (len && !waiting && !packed) {
            waiting = true;
            document.getElementById('raid-load').hidden = false;
            touch?.mode(0);
          }
          return packed?.length || 0;
        }
        if (packed?.length !== len) return 0;
        new Uint8Array(wasm_memory.buffer, ptr, len).set(packed);
        consumed = true;
        packed = null;
        document.getElementById('raid-load').hidden = true;
        screen.focus({preventScroll:true});
        return len;
      };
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
      const bankKey = 'nanhu.extraction.v3';
      let baseline = null, pendingBank = null, bankBusy = false, bankRetry = 0;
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
          // A failed read is never permission to overwrite an existing save.
          // Only allow a retry against empty storage, never a populated slot.
          warnBank('暂时无法读取仓库，使用临时配置。请恢复存储权限后刷新。');
          return 0;
        }
      };
      env.nanhu_bank_invalid = () => warnBank('仓库记录无法读取，已保留原记录。本页改动不会保存。');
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
      let flushing = false, requested = false, lastStamp = 0, retryFlush, retryFlushPending = false;
      // Only v1 journal keys exactly matching stageEdit's own key format can
      // be discarded as malformed; never touch unknown/future keys.
      const ownSettingEdit = key => /^\d+\.[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(key.slice(edits[0].length));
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
      function compact(index, lockHeld = false) {
        const store = window.localStorage;
        const names = Object.keys(store);
        const keys = names.filter(k=>k.startsWith(edits[index])).sort();
        const guarded = index ? names.includes(recordGuard) : names.some(k=>k.startsWith(settingGuard));
        if (!keys.length && !guarded) return;
        const primary = index ? recordKey : settingsKey;
        const rawValue = store.getItem(primary);
        let value = index ? readRecords(rawValue) : readSettings(rawValue);
        if (!value && !keys.length && (index || !guarded)) return;
        let mask = 0, validGuard = false;
        const invalidSettings = [];
        const cleanInvalid = () => {
          // An interrupted/concurrent writer may already have repaired a key.
          for (const [key, raw, shared] of invalidSettings) {
            // Guard keys are shared. Only remove them under the same
            // cooperative lock as other writers; unique pending IDs are not reused.
            if ((!shared || lockHeld) && store.getItem(key) === raw) store.removeItem(key);
          }
        };
        if (index) {
          const saved = readRecords(store.getItem(recordGuard));
          if (saved) value = mergeRecords(saved, value);
        } else {
          value ||= defaults;
          if (guarded) for (const field of fields) {
            const key = settingGuard + field;
            const raw = store.getItem(key);
            const saved = readSettings(raw);
            if (saved) {
              validGuard = true;
              value = (value & ~field) | (saved & field);
            } else if (raw !== null) invalidSettings.push([key,raw,true]);
          }
        }
        const applied = [];
        for (const key of keys) {
          const raw = store.getItem(key);
          if (!raw) {
            if (!index && raw !== null && ownSettingEdit(key)) invalidSettings.push([key,raw]);
            continue;
          }
          if (index) {
            const row = readRecords(raw);
            if (!row) continue;
            value = mergeRecords(row, value);
          } else {
            const comma = raw.indexOf(',');
            const pair = comma >= 0 && comma === raw.lastIndexOf(',')
              ? [raw.slice(0,comma),raw.slice(comma+1)] : [];
            const [from, to] = pair.map(t=>readSettings(t));
            if (!from || !to) {
              if (ownSettingEdit(key)) invalidSettings.push([key,raw]);
              continue;
            }
            mask |= changedFields(from, to);
            value = combineSettings(value, from, to);
          }
          applied.push(key);
        }
        if (!applied.length && (index ? !guarded : !validGuard)) {
          cleanInvalid();
          return;
        }
        const next = JSON.stringify(value);
        // Only update fields that were actually edited. On interruption the
        // pending entries remain until both the checkpoint and v1 are durable.
        if (index) {
          if (store.getItem(recordGuard) !== next) store.setItem(recordGuard, next);
        } else {
          for (const field of fields) {
            if (mask & field) {
              const key = settingGuard + field;
              if (store.getItem(key) !== next) store.setItem(key, next);
            }
          }
        }
        if (rawValue !== next) store.setItem(primary, next);
        for (const key of applied) store.removeItem(key);
        if (applied.length || rawValue !== next) changes |= 1 << index;
        cleanInvalid();
      }
      function flush() {
        if (flushing) { requested = true; return; }
        flushing = true;
        clearTimeout(retryFlush);
        retryFlush = undefined;
        retryFlushPending = false;
        let failed = false;
        const work = lockHeld => {
          for (const index of [0,1]) {
            try { compact(index, lockHeld); }
            catch { failed = true; }
          }
        };
        Promise.resolve().then(() => window.navigator?.locks?.request
          ? window.navigator.locks.request('nanhu:save-v1', () => work(true)) : work(false))
          .catch(() => work(false)).finally(()=>{
            flushing = false;
            if (commitFailed !== failed) {
              commitFailed = failed;
              updateSaveWarning();
            }
            if (requested) { requested = false; flush(); }
            else if (failed) {
              if (document.hidden) retryFlushPending = true;
              else retryFlush = setTimeout(flush, 2000);
            }
          });
      }
      // A failed periodic retry does not need to wake a hidden page. Pending
      // durable edits remain untouched; the next visible frame restarts work.
      saveVisibility = () => {
        if (document.hidden) {
          if (retryFlush !== undefined) {
            clearTimeout(retryFlush);
            retryFlush = undefined;
            retryFlushPending = true;
          }
        } else if (retryFlushPending) {
          retryFlushPending = false;
          flush();
        }
      };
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
      env.nanhu_thump = (ptr, count, rate) => {
        if (mode !== 1 || !active() || effects?.state !== 'running') return;
        const hit = sound(ptr, count, rate);
        hit.connect(effects.destination);
        hit.start();
      };
      // A dedicated bridge for the short paper fold on ordinary map UI
      // edges. Do not relax the existing gameplay-only sound gate.
      env.nanhu_map_fold = (ptr, count, rate) => {
        if ((mode !== 1 && mode !== 2 && mode !== 3) || !active() ||
            effects?.state !== 'running' || rate !== 24000 ||
            (count !== 2400 && count !== 3360) || !Number.isInteger(ptr) ||
            ptr < 0 || ptr % 4 !== 0 || ptr + count * 4 > wasm_memory.buffer.byteLength) return;
        if (paperSources.size >= 4) {
          releaseOrdinary(paperSources, paperSources.values().next().value, true);
        }
        const paper = sound(ptr, count, rate);
        paper.connect(effects.destination);
        paper.onended = () => releaseOrdinary(paperSources, paper, false);
        paperSources.add(paper);
        try { paper.start(); } catch { releaseOrdinary(paperSources, paper, false); }
      };
      env.nanhu_map_silence = () => stopPaperFoley();
      // Ordinary roaming one-shots must stop when paused, hidden or muted;
      // this adapter does not broaden either gameplay thump or map paper modes.
      const roamingLengths = new Set([2400,2880,3000,3240,3600,3720,4320,6000,7200]);
      const rainContactLengths = new Set([1920,2640]);
      env.nanhu_roaming_foley = (ptr,count,rate) => {
        const rainContact = rainContactLengths.has(count);
        if (mode !== 1 || !active() || effects?.state !== 'running' ||
            rate !== 24000 || (!roamingLengths.has(count) && !rainContact) || !Number.isInteger(ptr) ||
            ptr < 0 || ptr % 4 !== 0 || ptr + count * 4 > wasm_memory.buffer.byteLength) return;
        // Rain overlays have an independent single-source bank. A busy
        // overlay is dropped; it cannot evict a normal ordinary cue.
        const bank = rainContact ? rainContactSources : roamingSources;
        if (rainContact && bank.size >= 1) return;
        if (!rainContact && bank.size >= 4) {
          releaseOrdinary(bank, bank.values().next().value, true);
        }
        const source = sound(ptr,count,rate);
        source.connect(effects.destination);
        source.onended = () => releaseOrdinary(bank, source, false);
        bank.add(source);
        try { source.start(); } catch { releaseOrdinary(bank, source, false); }
      };
      env.nanhu_roaming_silence = () => stopRoamingFoley();
      // Separate single-source natural ambience. Do not admit extra modes or
      // enlarge existing PCM bridges. The Rust scheduler also gates ordinary play.
      const ambientLengths = new Set([16800,23040,26400,28800]);
      const ambientAllowed = () => mode === 1 && !eventActive && active() && effects?.state === 'running';
      env.nanhu_ambient_play = (ptr,count,rate,gain) => {
        if (!ambientAllowed()) return stopAmbient();
        if (rate !== 24000 || !ambientLengths.has(count) || !Number.isInteger(ptr) ||
            ptr < 0 || ptr % 4 !== 0 || ptr + count * 4 > wasm_memory.buffer.byteLength ||
            !Number.isFinite(gain) || gain <= 0 || gain > .25) return;
        stopAmbient();
        const source = sound(ptr,count,rate);
        const level = effects.createGain();
        level.gain.value = gain;
        source.connect(level);
        level.connect(effects.destination);
        ambience = {source,level};
        source.onended = () => {
          if (ambience?.source === source) ambience = undefined;
          source.disconnect?.();
          level.disconnect?.();
        };
        source.start();
      };
      env.nanhu_ambient_gain = gain => {
        if (!ambientAllowed() || !Number.isFinite(gain) || gain <= 0 || gain > .25) return stopAmbient();
        ambience?.level.gain.setTargetAtTime(gain,effects.currentTime,.035);
      };
      env.nanhu_ambient_silence = () => stopAmbient();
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
      env.nanhu_solo_item = (ptr, len, reserve) => {
        if (!touch?.enabled || (lastItem?.ptr === ptr && lastItem.reserve === reserve)) return;
        const name = lastItem?.ptr === ptr ? lastItem.name :
          new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
        lastItem = {ptr, name, reserve};
        touch.soloItem(lastItem);
      };
      env.nanhu_touch = flags => {
        // Query calls (-3, -4) must not move the FPS widget between frames.
        if (flags === -1 || flags === -2 || flags === -5 || flags === -6 || flags === -7 || flags === -8 || flags === -9) {
          const page = flags === -1 ? 'title' : flags === -6 ? 'workshop' : flags === -7 ? 'about' : flags === -8 ? 'depot' : flags === -9 ? 'library' : 'panel';
          if (screen.dataset.menuPage !== page) {
            if (page === 'about') {
              screen.setAttribute('aria-description', '关于项目。流年酱（总负责人，打开 GitHub 主页），Blueberry（图书馆攻防），陈(ง •̀_•́)ง（项目反馈策划）。联系 QQ 3510858636。用上下键选择个人主页、项目地址或返回，回车确认。');
            } else if (screen.dataset.menuPage === 'about') {
              screen.removeAttribute('aria-description');
            }
            screen.dataset.menuPage = page;
          }
        }
        return touch?.state(flags) ?? 0;
      };
      env.nanhu_status = () => !active() ? -1 : locked() && !drag ? 1 : drag || (pending && mode === 1) ? 2 : 0;
      env.nanhu_dx = () => {const x=dx; dx=0; return x;};
      env.nanhu_dy = () => {const y=dy; dy=0; return y;};
      env.nanhu_event = active => {
        eventActive = Boolean(active);
        if (eventActive) stopAmbient();
        reset();
        updateCursor();
      };
      env.nanhu_mode = value => {
        if (graphicsLost) return;
        const prev = mode;
        if (value >= 2 && prev < 2) resumeLock = locked() && !drag;
        mode = value;
        touch?.mode(value);
        if (mode === 0 || mode === 5) pauseSong();
        screen.dataset.mode = ['paused','playing','map','map','journal','menu','lesson','planning'][mode];
        reset();
        // Focusing an inactive frame here steals focus and re-enters WASM
        // through its window focus callback while the game is borrowing it.
        if (mode === 5 && active() && !screen.closest?.("[inert]")) screen.focus({preventScroll:true});
        // Opening/closing the ordinary map still allows its fold sound.
        // Other UI/paused modes retire only the paper bank, not other audio.
        if (mode !== 1 && mode !== 2 && mode !== 3) stopPaperFoley();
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
      let updNoticeTitle = '', updNoticeBody = '', updNoticeUrl = '', updNoticeIcon = 'info';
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
        updNoticeTitle = '';
        updNoticeBody = '';
        updNoticeUrl = '';
        updNoticeIcon = 'info';
        updChangelog = '';
        updMaintMsg = '';
      };
      let preloadStarted = false;
      env.nanhu_update_check = () => {
        if (delivery && !preloadStarted) {
          preloadStarted = true;
          setTimeout(() => delivery.whenActive(fetchPack), 250);
        }
        if (updStatus === 1) return;
        updStatus = 1;
        fetch('https://app.liunianai.cn/api/v1/app/bootstrap?channel=stable', {
          headers: {
            'X-App-Package': 'cn.liunianai.wulilife.nanhu',
            'X-App-Version-Code': '1770',
            'X-App-Version-Name': '1.7.7',
          },
        }).then(r => r.json()).then(json => {
          const data = json?.ok ? json.data : null;
          if (!data) { resetNotices(); updStatus = 6; return; }
          const u = data.update || {};
          updVer = String(u.version_name || '1.7.7');
          updCode = Number(u.version_code || 0) >>> 0;
          updSizeKb = Math.round(Number(u.file_size || 0) / 1024) >>> 0;
          const rawUrl = String(u.download_url || '').trim();
          updUrl = isSafeHttpsUrl(rawUrl) ? rawUrl : 'https://app.liunianai.cn/apps/wuli-life-nanhu';
          const list = Array.isArray(data.announcements)
            ? data.announcements
              .filter(a => a && a.enabled !== false && (a.title || a.body || a.content || a.message))
              .sort((a, b) => (Number(b.priority) || 0) - (Number(a.priority) || 0))
            : [];
          const top = list[0];
          updNoticeTitle = top ? String(top.title || '').trim() : '';
          updNoticeBody = top ? String(top.body || top.content || top.message || '').trim() : '';
          const rawNoticeUrl = top ? String(top.action_url || '').trim() : '';
          updNoticeUrl = isSafeHttpsUrl(rawNoticeUrl) ? rawNoticeUrl : '';
          updNoticeIcon = top ? String(top.icon || top.level || 'info').trim() : 'info';
          updChangelog = String(u.changelog || '').trim();
          updMaintMsg = String(data.maintenance?.message || data.config?.maintenance?.message || '').trim();
          if ((u.has_update || updCode > 1770) && updVer) {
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
      env.nanhu_update_notice_title = (ptr, cap) => writeUtf8(updNoticeTitle, ptr, cap);
      env.nanhu_update_notice_body = (ptr, cap) => writeUtf8(updNoticeBody, ptr, cap);
      env.nanhu_update_notice_has_url = () => updNoticeUrl ? 1 : 0;
      env.nanhu_update_changelog = (ptr, cap) => writeUtf8(updChangelog, ptr, cap);
      env.nanhu_update_maint_msg = (ptr, cap) => writeUtf8(updMaintMsg, ptr, cap);
      env.nanhu_open_notice_url = () => {
        if (isSafeHttpsUrl(updNoticeUrl)) {
          window.open(updNoticeUrl, '_blank', 'noopener,noreferrer');
        }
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
          'X-App-Version-Code':'1770',
          'X-App-Version-Name':'1.7.7',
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
      start('./nanhu.wasm?v=1521-library');
    }
  }
})();
