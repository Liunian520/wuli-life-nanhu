// The public builder replaces the placeholder. Local single-file builds do
// not contact the admission service and have no separate raid assets.
(() => {
  const phase = document.getElementById('phase');
  const detail = document.getElementById('step');
  const amount = document.getElementById('amount');
  const rail = document.getElementById('rail');
  const fill = document.getElementById('fill');
  const elapsed = document.getElementById('elapsed');
  const boot = document.getElementById('boot');
  const bootCanvas = document.getElementById('glcanvas');
  let scrollFrame = 0;
  function scheduleScrollCheck() {
    if (!boot?.isConnected || bootCanvas?.hasAttribute('data-mode') || document.hidden || scrollFrame) return;
    scrollFrame = requestAnimationFrame(() => {
      scrollFrame = 0;
      if (!boot.isConnected || bootCanvas?.hasAttribute('data-mode')) return;
      const overflow = boot.scrollHeight > boot.clientHeight + 1;
      if (boot.hasAttribute('data-scroll') !== overflow) {
        boot.toggleAttribute('data-scroll', overflow);
        if (overflow) boot.tabIndex = 0;
        else boot.removeAttribute('tabindex');
      }
    });
  }
  // Percentages are a weighted startup plan. The detail line reports real
  // transfer sizes or task counts. A slow stage never advances on a timer.
  function show(label, value, note) {
    if (!phase?.isConnected) return;
    let changed = false;
    if (phase.textContent !== label) { phase.textContent = label; changed = true; }
    if (detail.textContent !== note) { detail.textContent = note; changed = true; }
    const pct = String(Math.round(value));
    const text = pct + '%';
    if (amount.textContent !== text) { amount.textContent = text; changed = true; }
    if (rail.getAttribute('aria-valuenow') !== pct) rail.setAttribute('aria-valuenow', pct);
    if (fill.style.width !== text) fill.style.width = text;
    if (changed) scheduleScrollCheck();
  }
  window.nanhuBoot = show;
  if (boot && elapsed) {
    let timer = null;
    let disposed = false;
    const resizeObserver = typeof ResizeObserver === 'function'
      ? new ResizeObserver(scheduleScrollCheck) : null;
    const removalObserver = new MutationObserver(() => {
      if (!boot.isConnected || !elapsed.isConnected || bootCanvas?.hasAttribute('data-mode')) dispose();
    });
    function stopClock() {
      if (timer !== null) { clearInterval(timer); timer = null; }
    }
    function dispose() {
      if (disposed) return;
      disposed = true;
      stopClock();
      boot.removeAttribute('data-scroll');
      boot.removeAttribute('tabindex');
      if (scrollFrame) { cancelAnimationFrame(scrollFrame); scrollFrame = 0; }
      resizeObserver?.disconnect();
      removalObserver.disconnect();
      document.removeEventListener('visibilitychange', visibility);
      window.removeEventListener('resize', scheduleScrollCheck);
    }
    function tick() {
      if (!elapsed.isConnected) { dispose(); return; }
      if (document.hidden) return;
      const text = (performance.now()/1000).toFixed(1) + ' s';
      if (elapsed.textContent !== text) elapsed.textContent = text;
    }
    function visibility(initial = false) {
      if (!boot.isConnected || !elapsed.isConnected || bootCanvas?.hasAttribute('data-mode')) { dispose(); return; }
      if (document.hidden) { stopClock(); return; }
      if (initial !== true) tick();
      if (timer === null) timer = setInterval(tick, 200);
      scheduleScrollCheck();
    }
    // These nodes exist only during the startup presentation. Disconnect
    // immediately when that surface or elapsed display is removed.
    for (const node of [boot, boot.parentElement, boot.parentElement?.parentElement,
      boot.parentElement?.parentElement?.parentElement, elapsed.parentElement,
      elapsed.parentElement?.parentElement]) {
      if (node) removalObserver.observe(node, {childList:true});
    }
    if (bootCanvas) removalObserver.observe(bootCanvas, {attributes:true, attributeFilter:['data-mode']});
    for (const node of [boot, document.getElementById('signature'), document.getElementById('loading')]) {
      if (node) resizeObserver?.observe(node);
    }
    document.addEventListener('visibilitychange', visibility);
    window.addEventListener('resize', scheduleScrollCheck);
    visibility(true);
  }
  const files = /*PUBLIC_ASSETS*/null;
  if (!files) return;
  const production = location.origin === 'https://app.liunianai.cn';
  const cacheName = 'nanhu-assets-v1';
  const inFlight = new Map();
  const panel = document.getElementById('access');
  const progress = document.getElementById('preload');
  const button = panel.querySelector('button');
  const info = panel.querySelector('span');

  function notice(text, action) {
    panel.hidden = false;
    info.textContent = text;
    button.hidden = !action;
    button.onclick = action || null;
  }

  // A lease belongs to this running page only. No account, cookies, device
  // identifier, or game state is sent. Heartbeats renew an existing seat only.
  const endpoint = '/nanhu-session.php';
  let lease = '', until = 0, active = false, timer, expiry, hiddenTimer, started = false;
  let failures = 0, pending = false, stopped = false;
  const id = () => Array.from(crypto.getRandomValues(new Uint8Array(32)),
    b => b.toString(16).padStart(2, '0')).join('');
  // Check the build on the initial join, before downloading anything.
  // A resume belongs to a running game and must not navigate away.
  const build = location.pathname.match(/^\/nanhu\/([a-f0-9]{16})\/(?:index\.html)?$/)?.[1];
  const body = (op, token) => JSON.stringify({op, token,
    build: op === 'join' && !started ? build : undefined
  });
  function release() {
    clearTimeout(timer);
    clearTimeout(expiry);
    const token = lease;
    lease = '';
    pending = active = false;
    until = 0;
    if (token && production) {
      fetch(endpoint, {method:'POST', body:body('leave', token), credentials:'omit',
        keepalive:true, cache:'no-store'}).catch(() => {});
    }
  }
  function freeze() {
    if (active && started) window.dispatchEvent(new Event('blur'));
    active = false;
  }
  function schedule(seconds) {
    clearTimeout(timer);
    if (document.hidden || stopped) return;
    timer = setTimeout(admit, Math.ceil((seconds + Math.random() * Math.min(seconds / 3, 5)) * 1000));
  }
  async function admit() {
    if (pending || document.hidden || stopped) return;
    clearTimeout(timer);
    if (!production) return enter();
    const start = Date.now();
    const renew = until > start;
    if (!renew) {
      freeze();
      if (started) notice('正在连接南湖校区…');
      else if (panel.hidden) show('正在连接南湖校区…', 1, '正在确认在线名额');
    }
    lease ||= id();
    const token = lease;
    pending = true;
    const ctrl = new AbortController();
    const timeout = setTimeout(() => ctrl.abort(), 12000);
    try {
      const r = await fetch(endpoint, {method:'POST', signal:ctrl.signal, credentials:'omit',
        cache:'no-store', redirect:'error', body:body(renew ? 'beat' : 'join', token)});
      const result = await r.json();
      if (lease !== token) return;
      if (!started && r.ok && result.current) {
        if (!/^[a-f0-9]{16}$/.test(result.current) || result.current === build) throw Error('Invalid release');
        stopped = true;
        lease = '';
        location.replace('/nanhu/' + result.current + '/');
        return;
      }
      if (r.status === 409 || r.status === 429 || r.status === 503) failures = 0;
      if (r.status === 409) {
        until = 0;
        freeze();
        notice('正在重新申请游戏名额…');
        schedule(1);
      } else if (r.status === 429) {
        freeze();
        notice(result.full ? '当前在线人数已满，正在等待空位…' : '进入人数较多，稍后自动重试…');
        schedule(result.full ? 22 : Math.min(30, Math.max(3, result.retry || 3)));
      } else if (r.ok && result.ttl === 120) {
        failures = 0;
        until = start + result.ttl * 1000;
        clearTimeout(expiry);
        expiry = setTimeout(() => {
          freeze();
          notice('正在恢复连接，进度已暂停…');
          admit();
        }, Math.max(1, until - Date.now()));
        schedule(38);
        if (!document.hidden) enter();
      } else if (r.status === 503 && !renew) {
        notice('服务暂忙，稍后自动重试…');
        schedule(Math.max(10, Math.min(60, result.retry || 30)));
      } else throw Error('Busy');
    } catch {
      if (lease !== token) return;
      if (until <= Date.now()) {
        freeze();
        notice('服务暂忙或网络中断，稍后自动重试…');
      }
      schedule(Math.min(60, 8 * 2 ** Math.min(failures++, 3)));
    } finally {
      clearTimeout(timeout);
      if (lease === token) pending = false;
    }
  }
  function visibility() {
    clearTimeout(hiddenTimer);
    if (document.hidden) {
      clearTimeout(timer);
      freeze();
      hiddenTimer = setTimeout(release, 20000);
    } else if (!stopped) {
      if (production && until > Date.now() + 12000) {
        enter();
        schedule(Math.min(38, (until - Date.now()) / 3000));
      } else admit();
    }
  }
  document.addEventListener('visibilitychange', visibility);
  window.addEventListener('pagehide', () => { freeze(); release(); });
  window.addEventListener('pageshow', e => { if (e.persisted) visibility(); });

  async function verify(bytes, expected) {
    const hash = new Uint8Array(await crypto.subtle.digest('SHA-256', bytes));
    return Array.from(hash, v => v.toString(16).padStart(2,'0')).join('') === expected;
  }
  function report(name, percent) {
    if (name === 'nanhu.wasm') show('正在下载游戏资源', 4 + percent * .57, '正在接收资源分块');
    else {
      progress.hidden = false;
      progress.textContent = '奶蛙资源  ' + percent + '%';
    }
  }
  // Only the ordinary startup WASM uses these bounded stream paths. The
  // background assets retain their existing network and cache behavior.
  async function boundedStartupBody(response, limit, onChunk = () => {}, signal) {
    if (!Number.isSafeInteger(limit) || limit < 0) throw Error('invalid startup size');
    if (signal?.aborted) throw Error('startup canceled');
    if (!response.body?.getReader) {
      // Legacy fallback cannot cancel individual chunks, but still checks size.
      const bytes = new Uint8Array(await response.arrayBuffer());
      if (signal?.aborted || bytes.byteLength > limit) throw Error('startup body exceeds size or canceled');
      onChunk(bytes.byteLength);
      return new Blob([bytes]);
    }
    const reader = response.body.getReader(), chunks = [];
    let size = 0;
    const cancel = () => { reader.cancel().catch(() => {}); };
    signal?.addEventListener('abort', cancel, {once:true});
    try {
      for (;;) {
        if (signal?.aborted) throw Error('startup canceled');
        const {value,done} = await reader.read();
        if (signal?.aborted) throw Error('startup canceled');
        if (done) break;
        if (value.byteLength > limit - size) throw Error('startup body exceeds size');
        // Check the shared compressed-stream budget before holding this chunk.
        onChunk(value.byteLength);
        chunks.push(value);
        size += value.byteLength;
      }
      return new Blob(chunks);
    } catch (e) {
      cancel();
      throw e;
    } finally {
      signal?.removeEventListener('abort', cancel);
      reader.releaseLock();
    }
  }

  async function startupNetwork(name, file, retry, signal) {
    let received = 0, last = 0, fallback = retry;
    function transfer(count, total) {
      received += count;
      const now = performance.now();
      if (now - last < 60 && received < total) return;
      last = now;
      const mb = n => (n / 1048576).toFixed(1);
      if (total) show(fallback ? '正在下载完整资源' : '正在下载游戏资源',
        4 + 52 * Math.min(1,received/total), mb(received) + ' / ' + mb(total) + ' MB');
    }
    async function part(path, maxBytes, onChunk, activeSignal) {
      const r = await fetch('./' + path, {signal:activeSignal, priority:'high', credentials:'omit',
        cache:retry ? 'reload' : 'force-cache'});
      if (!r.ok) throw Error('missing resource');
      return boundedStartupBody(r, maxBytes, onChunk, activeSignal);
    }
    if (typeof DecompressionStream === 'function' && !retry &&
        Number.isSafeInteger(file.compressed) && file.compressed > 0) {
      // A failed compressed attempt cancels its siblings, not the raw fallback.
      const split = new AbortController();
      const cancelSplit = () => split.abort();
      signal.addEventListener('abort', cancelSplit, {once:true});
      if (signal.aborted) cancelSplit();
      let compressed = 0;
      try {
        const parts = await Promise.all(file.parts.map(path => part(path, file.compressed, count => {
          if (count > file.compressed - compressed) throw Error('startup compressed size exceeded');
          compressed += count;
          transfer(count, file.compressed);
        }, split.signal)));
        if (compressed !== file.compressed) throw Error('startup compressed size mismatch');
        show('正在解压游戏资源', 57, '资源下载完成');
        const stream = new Blob(parts).stream().pipeThrough(new DecompressionStream('gzip'));
        const blob = await boundedStartupBody(new Response(stream), file.size, undefined, split.signal);
        if (blob.size !== file.size) throw Error('startup decoded size mismatch');
        const bytes = new Uint8Array(await blob.arrayBuffer());
        show('正在校验游戏资源', 60, '解压完成');
        if (signal.aborted) throw Error('startup canceled');
        const valid = bytes.length === file.size && await verify(bytes, file.hash);
        if (signal.aborted) throw Error('startup canceled');
        if (valid) return bytes;
      } catch (e) {
        if (signal.aborted) throw e;
      } finally {
        cancelSplit();
        signal.removeEventListener('abort', cancelSplit);
      }
    }
    if (signal.aborted) throw Error('startup canceled');
    fallback = true;
    received = last = 0;
    show('正在下载完整资源', 4, '使用原始文件');
    const raw = await part(name, file.size, count => transfer(count,file.size), signal);
    if (raw.size !== file.size) throw Error('startup raw size mismatch');
    const bytes = new Uint8Array(await raw.arrayBuffer());
    show('正在校验游戏资源', 60, '资源下载完成');
    if (signal.aborted) throw Error('startup canceled');
    const valid = bytes.length === file.size && await verify(bytes, file.hash);
    if (signal.aborted) throw Error('startup canceled');
    if (!valid) throw Error('corrupt resource');
    return bytes;
  }

  async function network(name, file, retry, signal) {
    const startup = name === 'nanhu.wasm';
    if (startup) return startupNetwork(name, file, retry, signal);
    const priority = startup ? 'high' : 'low';
    let received = 0, last = 0, fallback = retry;
    function transfer(count, total) {
      received += count;
      const now = performance.now();
      if (now - last < 60 && received < total) return;
      last = now;
      const mb = n => (n / 1048576).toFixed(1);
      if (total) show(fallback ? '正在下载完整资源' : '正在下载游戏资源',
        4 + 52 * Math.min(1,received/total), mb(received) + ' / ' + mb(total) + ' MB');
    }
    async function part(path) {
      const r = await fetch('./' + path, {signal, priority, credentials:'omit',
        cache:retry ? 'reload' : 'force-cache'});
      if (!r.ok) throw Error('missing resource');
      const full = path === name;
      const total = full ? file.size : file.compressed;
      if (!startup || !total || !r.body?.getReader) return new Uint8Array(await r.arrayBuffer());
      const reader = r.body.getReader(), chunks = [];
      for (;;) {
        const {value,done} = await reader.read();
        if (done) break;
        if (fallback && !full) { reader.cancel().catch(()=>{}); throw Error('using fallback'); }
        chunks.push(value);
        transfer(value.byteLength,total);
      }
      return new Blob(chunks);
    }
    // Three immutable CDN parts. Do not run the background pack through
    // the foreground progress display, even on a slow connection.
    if (typeof DecompressionStream === 'function' && !retry) {
      try {
        let done = 0;
        const connection = navigator.connection;
        const serial = !startup && (connection?.saveData ||
          ['slow-2g', '2g', '3g'].includes(connection?.effectiveType));
        const load = async path => {
          const bytes = await part(path);
          if (!startup || !file.compressed) report(name, Math.round(90 * ++done / file.parts.length));
          return bytes;
        };
        const parts = [];
        if (serial) {
          for (const path of file.parts) parts.push(await load(path));
        } else parts.push(...await Promise.all(file.parts.map(load)));
        if (startup) show('正在解压游戏资源', 57, '资源下载完成');
        const stream = new Blob(parts).stream().pipeThrough(new DecompressionStream('gzip'));
        const bytes = new Uint8Array(await new Response(stream).arrayBuffer());
        if (startup) show('正在校验游戏资源', 60, '解压完成');
        if (bytes.length === file.size && await verify(bytes, file.hash)) return bytes;
      } catch (e) { if (signal.aborted) throw e; }
    }
    fallback = true;
    received = last = 0;
    if (startup) show('正在下载完整资源', 4, '使用原始文件');
    const raw = await part(name);
    const bytes = raw instanceof Blob ? new Uint8Array(await raw.arrayBuffer()) : raw;
    if (startup) show('正在校验游戏资源', 60, '资源下载完成');
    if (bytes.length !== file.size || !await verify(bytes, file.hash)) throw Error('corrupt resource');
    return bytes;
  }
  async function retrieve(name, retry, ready) {
    const file = files[name];
    const key = location.origin + '/nanhu/cache/' + name + '/' + file.hash;
    let store, hit;
    try {
      store = await caches.open(cacheName);
      hit = !retry && await store.match(key);
      if (hit) {
        if (name === 'nanhu.wasm') show('正在读取本地资源', 32, '使用浏览器缓存');
        const cacheBody = name === 'nanhu.wasm' ? await boundedStartupBody(hit, file.size) : hit;
        const bytes = new Uint8Array(await cacheBody.arrayBuffer());
        if (name === 'nanhu.wasm') show('正在校验本地资源', 60, '使用浏览器缓存');
        if (bytes.length === file.size && await verify(bytes, file.hash)) return bytes;
        await store.delete(key);
      }
    } catch {
      // Read failure/oversize on a startup hit: remove only its exact key.
      if (name === 'nanhu.wasm' && hit && store) {
        try { await store.delete(key); } catch { /* Cache cleanup is optional. */ }
      }
      // Private browsing and low storage must still allow play.
    }
    report(name, 0);
    const ctrl = new AbortController();
    const timeout = setTimeout(() => ctrl.abort(), 90000);
    let bytes;
    try { bytes = await network(name, file, retry, ctrl.signal); }
    finally { clearTimeout(timeout); }
    // Start compilation during the optional cache write. Keep the cross-tab
    // lock until the write finishes so other pages can reuse this response.
    ready?.(bytes);
    if (store) {
      try {
        await store.put(key, new Response(bytes));
        const old = (await store.keys()).filter(r => r.url.startsWith(key.slice(0,-64)) && r.url !== key);
        for (const entry of old.slice(0,-1)) await store.delete(entry);
      } catch { /* A cache write is optional. */ }
    }
    return bytes;
  }
  function get(name, retry = false, ready) {
    if (!inFlight.has(name)) {
      let running;
      const work = () => running ||= retrieve(name, retry, ready);
      // Storage restrictions may disable Web Locks. Reuse the same promise
      // if the callback ran, so a network error never starts a duplicate.
      const request = Promise.resolve().then(() => navigator.locks?.request
        ? navigator.locks.request('nanhu:' + files[name].hash, work) : work()).catch(work);
      inFlight.set(name, request.finally(() => {
        inFlight.delete(name);
        if (name === 'raid.bin') progress.hidden = true;
      }));
    }
    return inFlight.get(name);
  }
  let run, deferred, retryWasm = false, reconnects = 0;
  function retryLaunch() {
    window.removeEventListener('online', retryLaunch);
    stopped = false;
    admit();
  }
  // A failed heartbeat normally backs off. Resume promptly after reconnection,
  // without bypassing a full queue or starting a second game.
  window.addEventListener('online', () => {
    reconnects++;
    if (failures && !stopped && !active) admit();
  });
  async function enter() {
    active = true;
    panel.hidden = true;
    if (started) {
      const job = deferred;
      deferred = null;
      job?.();
      return;
    }
    started = true;
    const attempt = reconnects;
    // A scoped worker also recovers old /nanhu/ bookmarks at CDN nodes
    // that have not yet evicted the pre-launcher HTML. No asset caching.
    if (production && build && navigator.serviceWorker) {
      navigator.serviceWorker.register('/nanhu/current-v1.js', {
        scope:'/nanhu/', updateViaCache:'none'
      }).catch(() => {});
    }
    try {
      show('正在检查本地缓存', 3, production ? '在线名额已确认' : '准备游戏资源');
      const bytes = await new Promise((resolve,reject) => {
        get('nanhu.wasm', retryWasm, resolve).then(resolve,reject);
      });
      retryWasm = false;
      show('正在启动游戏引擎', 63, '资源校验完成');
      run(new Response(bytes, {headers:{'Content-Type':'application/wasm'}}));
    } catch {
      release();
      stopped = true;
      started = false;
      // Automatic recovery can still reuse a verified copy from another tab.
      // An explicit retry must bypass corrupt HTTP cache entries.
      const offline = !navigator.onLine;
      // The network can return before a failed fetch settles. Coalesce all
      // online events during this attempt, without looping on a bad asset.
      if (!offline && reconnects !== attempt) return retryLaunch();
      notice(offline ? '网络已断开，联网后将自动重试' : '游戏资源加载失败，请检查网络后重试', () => {
        retryWasm = true;
        retryLaunch();
      });
      window.addEventListener('online', retryLaunch, {once:true});
    }
  }
  window.nanhuDelivery = {
    start(callback) { run = callback; admit(); },
    whenActive(job) {
      if (this.allowed()) job();
      else deferred = job;
    },
    get, allowed: () => active && !document.hidden && (!production || until > Date.now())
  };
})();
